//! Menu rows on craft-ui: the rows, submenus and dividers of every menu (the menu bar, the
//! right-click menus, the drop-downs), so a menu function is shared by all of them.

use craft_ui::contract::{Props as _, Show as _};

/// A menu row's answer: whether it ran this pass, and its response for a tooltip.
pub struct Row {
    pub(crate) resp: egui::Response,
    ran: bool,
}

impl Row {
    pub fn clicked(&self) -> bool {
        self.ran
    }

    /// A checkbox row changed its value this pass (it ran).
    pub fn changed(&self) -> bool {
        self.ran
    }

    pub fn on_hover_text(self, t: impl Into<egui::WidgetText>) -> Self {
        Row { resp: self.resp.clone().on_hover_text(t), ran: self.ran }
    }

    /// A tooltip shown while the row is disabled (why it cannot run now).
    pub fn on_disabled_hover_text(self, t: impl Into<egui::WidgetText>) -> Self {
        Row { resp: self.resp.clone().on_disabled_hover_text(t), ran: self.ran }
    }
}

/// A caption over the rows after it (no row: it takes no click or focus).
pub fn heading(ui: &mut egui::Ui, label: &str) {
    craft_ui::menu::MenuItem::heading(label.to_owned()).show(ui);
}

/// A command row: its label, its shortcut at the end, its description as the tooltip.
pub fn item(ui: &mut egui::Ui, enabled: bool, label: &str, shortcut: &str, doc: &str) -> Row {
    let mut m = craft_ui::menu::MenuItem::new(label.to_owned()).enabled(enabled);
    if !shortcut.is_empty() {
        m = m.shortcut(crate::shortcuts::display(shortcut));
    }
    if !doc.is_empty() {
        m = m.tooltip(doc.to_owned());
    }
    let out = m.show(ui);
    Row { resp: out.response.clone(), ran: out.ran && enabled }
}

/// A row with a check mark while `on`.
pub fn check(ui: &mut egui::Ui, enabled: bool, on: bool, label: &str, shortcut: &str) -> Row {
    let mut m = craft_ui::menu::MenuItem::new(label.to_owned()).enabled(enabled).check(on);
    if !shortcut.is_empty() {
        m = m.shortcut(crate::shortcuts::display(shortcut));
    }
    let out = m.show(ui);
    Row { resp: out.response.clone(), ran: out.ran && enabled }
}

/// A submenu row and its rows.
pub fn submenu(ui: &mut egui::Ui, label: impl Into<String>, mut body: impl FnMut(&mut egui::Ui)) {
    craft_ui::menu::Menu::submenu_row(ui, label.into(), |ui, _| body(ui));
}

/// The line between groups of rows.
pub fn sep(ui: &mut egui::Ui) {
    craft_ui::display::Divider::horizontal().show(ui);
}

/// A row with a radio mark while `on` (one of a group: a workspace, a time format).
pub fn radio(ui: &mut egui::Ui, enabled: bool, on: bool, label: &str, shortcut: &str) -> Row {
    let mut m = craft_ui::menu::MenuItem::new(label.to_owned()).enabled(enabled).radio_mark(on);
    if !shortcut.is_empty() {
        m = m.shortcut(crate::shortcuts::display(shortcut));
    }
    let out = m.show(ui);
    Row { resp: out.response.clone(), ran: out.ran && enabled }
}

/// A row that flips `v` (a check mark while it is on).
pub fn toggle(ui: &mut egui::Ui, v: &mut bool, label: &str) -> Row {
    let r = check(ui, true, *v, label, "");
    if r.clicked() {
        *v = !*v;
    }
    r
}

/// A right-click menu on `opener`: a craft context menu whose rows `body` draws (craft rows,
/// through the helpers above).
pub fn context(ui: &mut egui::Ui, label: &str, opener: &egui::Response, mut body: impl FnMut(&mut egui::Ui)) {
    use craft_ui::contract::ShowContainer as _;
    // craft opens a context menu when the right click lands in the opener's rect; a row wider than
    // its scrolled panel (the Files list) would then open its menu over the panels beside it, so
    // the opener counts only where it can be clicked (egui's clipped interact rect)
    let mut visible = opener.clone();
    visible.rect = opener.rect.intersect(opener.interact_rect);
    craft_ui::menu::Menu::context(label.to_owned(), &visible).show(ui, |ui, _| body(ui));
}

/// A drop-down menu on the button `opener`: a craft menu that a click on the button opens, with
/// `body`'s rows. Returns whether the menu is open (its body ran this pass).
pub fn dropdown(ui: &mut egui::Ui, label: &str, opener: &egui::Response, mut body: impl FnMut(&mut egui::Ui)) -> bool {
    use craft_ui::contract::ShowContainer as _;
    let mut visible = opener.clone();
    visible.rect = opener.rect.intersect(opener.interact_rect);
    let mut open = false;
    craft_ui::menu::Menu::new(label.to_owned())
        .opened_by(&visible, craft_ui::contract::Trigger::Click)
        .show(ui, |ui, _| {
            open = true;
            body(ui);
        });
    open
}

/// A text button that opens a drop-down menu (a top-level `menu_button`).
pub fn menu_button(ui: &mut egui::Ui, label: impl Into<String>, body: impl FnMut(&mut egui::Ui)) -> egui::Response {
    use craft_ui::contract::{Props as _, Show as _};
    let label: String = label.into();
    // a craft button with the chevron that says it opens a menu
    let r = craft_ui::buttons::Button::new(label.clone())
        .trailing_icon(craft_behavior::IconId::new("chevron_down"))
        .size(craft_theme::ControlSize::Sm)
        .show(ui)
        .response;
    dropdown(ui, &label, &r, body);
    r
}

/// A row that picks `value` for `cur` (a radio mark on the current one).
pub fn value<T: PartialEq>(ui: &mut egui::Ui, cur: &mut T, value: T, label: &str) -> Row {
    let r = radio(ui, true, *cur == value, label, "");
    if r.clicked() {
        *cur = value;
    }
    r
}

/// A picker: a craft button showing the current choice with a chevron, `width` points wide, that
/// opens a craft menu of the choices (`body`'s rows).
pub fn combo(ui: &mut egui::Ui, width: f32, text: impl Into<String>, body: impl FnMut(&mut egui::Ui)) -> egui::Response {
    use craft_ui::contract::{Props as _, Show as _};
    let text: String = text.into();
    let r = ui
        .allocate_ui_with_layout(egui::vec2(width, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            craft_ui::buttons::Button::new(text.clone())
                .trailing_icon(craft_behavior::IconId::new("chevron_down"))
                .sizing(craft_ui::contract::Sizing::FillWidth)
                .align(craft_ui::primitives::HAlign::Start)
                .show(ui)
                .response
                .clone()
        })
        .inner;
    dropdown(ui, &text, &r, body);
    r
}
