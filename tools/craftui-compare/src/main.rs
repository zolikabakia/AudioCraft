//! Three AudioCraft panels rebuilt from craft-ui components, rendered offscreen to PNG files, so
//! they can be set beside AudioCraft's own panels: the Files panel, the Effects Rack and the New
//! Audio File dialog, with the same content as AudioCraft's demo session.
//!
//! `cargo run --release -- <out folder>`

use craft_behavior::{ColumnKey, ColumnWidth, Selection, keyed};
use craft_ui::buttons::Button;
use craft_ui::contract::{Bind, ColumnSpec, Entry, SelectMode, Show as _, ShowCollection as _, ShowContainer as _};
use craft_ui::fonts::{I18nScripts, UiFonts};
use craft_ui::form::{Field, SliderField};
use craft_ui::list::ListRow;
use craft_ui::pickers::Select;
use craft_ui::sections::Panel;
use craft_ui::table::Table;
use craft_ui::text::TextField;
use craft_ui::testing::Fixture;
use craft_ui::testing::snapshot::Renderer;
use craft_ui_panels::dialog::DialogFrame;
use egui::{Ui, Vec2};
use std::borrow::Cow;
use std::path::PathBuf;

mod rack;

const NAME: ColumnKey = ColumnKey::new("name");
const STATUS: ColumnKey = ColumnKey::new("status");
const DURATION: ColumnKey = ColumnKey::new("duration");
const SLOT: ColumnKey = ColumnKey::new("slot");
const EFFECT: ColumnKey = ColumnKey::new("effect");

#[derive(Clone)]
struct FileRow {
    id: u32,
    name: &'static str,
    status: &'static str,
    duration: &'static str,
}

const FILES: [FileRow; 3] = [
    FileRow { id: 1, name: "Untitled Session 1", status: "", duration: "" },
    FileRow { id: 2, name: "Demo Melody.wav *", status: "", duration: "0:09.000" },
    FileRow { id: 3, name: "Demo Beat.wav *", status: "", duration: "0:04.000" },
];

fn files_panel(ui: &mut Ui, selected: &mut Selection<u32>) {
    Panel::new("Files").titled().show(ui, |ui, _| {
        let columns = vec![
            ColumnSpec::new(NAME, "Name", ColumnWidth::fill(1.0)),
            ColumnSpec::new(STATUS, "Status", ColumnWidth::Fixed(70.0)),
            ColumnSpec::new(DURATION, "Duration", ColumnWidth::Fixed(80.0)),
        ];
        let source = keyed(&FILES, |f| f.id).with_text(|f| Cow::Borrowed(f.name));
        let _ = Table::new("Files", columns)
            .select(SelectMode::Multi)
            .selection(Bind::bound(selected))
            .show_items(ui, &source, &mut |id, icx| {
                let f = FILES.iter().find(|f| f.id == *id).cloned().unwrap_or(FILES[0].clone());
                ListRow::new(f.name).cells(icx.cells()).cell(STATUS, f.status).cell(DURATION, f.duration)
            });
    });
}

#[derive(Clone)]
struct SlotRow {
    id: u32,
    effect: &'static str,
}

const SLOTS: [SlotRow; 6] = [
    SlotRow { id: 1, effect: "" },
    SlotRow { id: 2, effect: "" },
    SlotRow { id: 3, effect: "" },
    SlotRow { id: 4, effect: "" },
    SlotRow { id: 5, effect: "" },
    SlotRow { id: 6, effect: "" },
];

fn effects_rack(ui: &mut Ui, preset: &mut u32, mix: &mut f64) {
    let presets = [Entry::new(0u32, "(Default)"), Entry::new(1, "Vocal Chain"), Entry::new(2, "Master Polish")];
    Panel::new("Effects Rack").titled().show(ui, |ui, _| {
        Field::new("Presets").show(ui, |ui, _| {
            Select::new("Presets", Bind::bound(preset), &presets).show(ui);
        });
        let columns = vec![ColumnSpec::new(SLOT, "Slot", ColumnWidth::Fixed(40.0)), ColumnSpec::new(EFFECT, "Effect", ColumnWidth::fill(1.0))];
        let source = keyed(&SLOTS, |s| s.id).with_text(|s| Cow::Borrowed(s.effect));
        let mut picked: Selection<u32> = Selection::new(vec![], None, None);
        let _ = Table::new("Track Effects", columns).select(SelectMode::Single).selection(Bind::bound(&mut picked)).show_items(
            ui,
            &source,
            &mut |id, icx| {
                let s = SLOTS.iter().find(|s| s.id == *id).cloned().unwrap_or(SLOTS[0].clone());
                ListRow::new(s.id.to_string()).cells(icx.cells()).cell(EFFECT, s.effect)
            },
        );
        SliderField::new("Mix (dry - wet, %)", Bind::bound(mix), 0.0..=100.0).show(ui);
    });
}

fn new_file_dialog(ui: &mut Ui, name: &mut String, rate: &mut u32, channels: &mut u32, bits: &mut u32) {
    let rates: Vec<Entry<u32>> = [192_000u32, 96_000, 48_000, 44_100, 32_000, 22_050]
        .into_iter()
        .map(|r| Entry::new(r, format!("{r} Hz")))
        .collect();
    let chans = [Entry::new(1u32, "Mono"), Entry::new(2, "Stereo"), Entry::new(6, "5.1")];
    let depths = [Entry::new(8u32, "8"), Entry::new(16, "16"), Entry::new(24, "24"), Entry::new(32, "32 (float)")];
    DialogFrame::new("New Audio File")
        .footer(|ui, _| {
            Button::new("Cancel").show(ui);
            Button::new("OK").show(ui);
        })
        .show(ui, |ui, _| {
            Field::new("File Name").show(ui, |ui, _| {
                TextField::new("File Name", Bind::bound(name)).show(ui);
            });
            Field::new("Sample Rate").show(ui, |ui, _| {
                Select::new("Sample Rate", Bind::bound(rate), &rates).show(ui);
            });
            Field::new("Channels").show(ui, |ui, _| {
                Select::new("Channels", Bind::bound(channels), &chans).show(ui);
            });
            Field::new("Bit Depth").show(ui, |ui, _| {
                Select::new("Bit Depth", Bind::bound(bits), &depths).show(ui);
            });
        });
}

/// `look`: a built-in craft theme at Compact density (closer to AudioCraft), or `None` for
/// craft's default dark theme at its default density.
fn render(out: &std::path::Path, look: Option<&str>, name: &str, room: Vec2, show: impl FnMut(&mut Ui) + 'static) {
    let mut fixture = Fixture::new(show);
    UiFonts::new(&I18nScripts).install(fixture.ctx());
    fixture.room(room).theme(craft_theme::Mode::Dark, craft_theme::Contrast::Standard).pixels_per_point(1.25).record_paint();
    if let Some(id) = look {
        if let Ok(theme) = craft_theme::ThemeId::parse(id) {
            fixture.theme_id(theme);
        }
        fixture.density(craft_theme::Size::Compact);
    }
    let name = match look {
        Some(id) => format!("craftui-{id}-{name}"),
        None => format!("craftui-{name}"),
    };
    let name = name.as_str();
    fixture.idle(4).advance(1.0).idle(4);
    let Some(paint) = fixture.take_paint() else {
        eprintln!("{name}: nothing painted");
        return;
    };
    let mut renderer = Renderer::new();
    match renderer.render(fixture.ctx(), paint) {
        Ok(img) => {
            // keep only what was painted
            let (w, h) = img.dimensions();
            let (mut x1, mut y1) = (0, 0);
            for y in 0..h {
                for x in 0..w {
                    if img.get_pixel(x, y)[3] > 0 {
                        x1 = x1.max(x + 1);
                        y1 = y1.max(y + 1);
                    }
                }
            }
            let img = image::imageops::crop_imm(&img, 0, 0, x1.max(1), y1.max(1)).to_image();
            let p = out.join(format!("{name}.png"));
            match img.save(&p) {
                Ok(()) => println!("{}", p.display()),
                Err(e) => eprintln!("{name}: {e}"),
            }
        }
        Err(e) => eprintln!("{name}: {e}"),
    }
    renderer.finish();
}

/// The Effects Rack recreation in the "AudioCraft Dark" craft theme (audiocraft-theme.json) at
/// Compact density, panel coloured like AudioCraft's.
fn render_audiocraft_rack(out: &std::path::Path) {
    let mut st = rack::RackState { preset: 0, scope: 1, mix: 100.0 };
    let mut fixture = Fixture::new(move |ui| {
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, egui::Color32::from_rgb(28, 28, 28));
        rack::effects_rack(ui, &mut st);
    });
    UiFonts::new(&I18nScripts).install(fixture.ctx());
    let text = include_bytes!("../audiocraft-theme.json");
    match craft_theme::format::parse(text) {
        Ok(file) => {
            let env = craft_ui::runtime::env::RootEnv::default().library_theme(std::sync::Arc::new(file.theme));
            fixture.root(env);
        }
        Err(e) => eprintln!("audiocraft theme: {e:?}"),
    }
    fixture
        .room(rack::ROOM)
        .theme(craft_theme::Mode::Dark, craft_theme::Contrast::Standard)
        .density(craft_theme::Size::Compact)
        .pixels_per_point(1.25)
        .record_paint();
    fixture.idle(4).advance(1.0).idle(4);
    let Some(paint) = fixture.take_paint() else {
        eprintln!("rack: nothing painted");
        return;
    };
    let mut renderer = Renderer::new();
    match renderer.render(fixture.ctx(), paint) {
        Ok(img) => {
            let p = out.join("craftui-audiocraft-effects-rack.png");
            match img.save(&p) {
                Ok(()) => println!("{}", p.display()),
                Err(e) => eprintln!("rack: {e}"),
            }
        }
        Err(e) => eprintln!("rack: {e}"),
    }
    renderer.finish();
}

fn main() {
    let out = std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("craftui-panels"));
    let _ = std::fs::create_dir_all(&out);
    render_audiocraft_rack(&out);
    if std::env::args().nth(2).as_deref() == Some("rack") {
        return;
    }
    for look in [None, Some("craft.pro"), Some("craft.graphite")] {
        let mut sel = Selection::single(2u32);
        render(&out, look, "files", Vec2::new(330.0, 220.0), move |ui| files_panel(ui, &mut sel));
        let (mut preset, mut mix) = (0u32, 100.0f64);
        render(&out, look, "effects-rack", Vec2::new(330.0, 420.0), move |ui| effects_rack(ui, &mut preset, &mut mix));
        let (mut name, mut rate, mut ch, mut bits) = ("Untitled 1".to_string(), 48_000u32, 2u32, 32u32);
        render(&out, look, "new-file", Vec2::new(420.0, 320.0), move |ui| new_file_dialog(ui, &mut name, &mut rate, &mut ch, &mut bits));
    }
}
