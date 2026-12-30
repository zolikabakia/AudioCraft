# AudioCraft commands

Every feature is a command with a stable ID. Run commands from the menus, from the keyboard, from the Command Palette (Ctrl+Shift+P), or list them with `audiocraft --list-commands`. This file is generated from that output.

| ID | Title | Shortcut | What it does |
|---|---|---|---|
| `file.new` | New Audio File | Ctrl+N | Create an empty audio file (asks for sample rate, channels and bit depth). |
| `file.new_session` | New Multitrack Session | Ctrl+Shift+N | Create an empty multitrack session. |
| `file.open` | Open | Ctrl+O | Open a session or AudioCraft project first; audio files and videos are also available. |
| `file.import_video` | Import Video File... | Ctrl+Shift+I | Import a video in the background, show its frames in the Video panel and play its audio. |
| `file.import_folder` | Import Folder... |  | Import every audio file, video and session in a folder and its sub-folders (dragging a folder in does the same). |
| `file.convert_unsupported` | Convert Unsupported Files |  | Convert files AudioCraft can't read (WMV, WMA, FLV, AMR, DTS, DivX / Xvid and others) into formats it reads, with an FFmpeg downloaded on request or one you choose. The originals are never changed. |
| `file.save` | Save | Ctrl+S | Save the current file as WAV, or the session in Multitrack. |
| `file.save_as` | Save As | Ctrl+Shift+S | Save under a new name. |
| `file.close` | Close File | Ctrl+W | Close the current file. |
| `file.export_mixdown` | Export Multitrack Mixdown... |  | Export the whole session as one audio file, with format and sample type choices. |
| `file.batch_process` | Batch Processor... |  | Run a preset over many files and write the results into an output folder. |
| `file.export_report` | Export Analysis Report... |  | Save peak, RMS and loudness estimates of the current file as CSV. |
| `edit.undo` | Undo | Ctrl+Z | Undo the last change of the current file or session. |
| `edit.redo` | Redo | Ctrl+Shift+Z | Redo the last undone change. |
| `edit.cut` | Cut | Ctrl+X | Cut the selection to the clipboard. |
| `edit.copy` | Copy | Ctrl+C | Copy the selection to the clipboard. |
| `edit.paste` | Paste | Ctrl+V | Insert the clipboard at the playhead (replaces the selection). |
| `edit.mix_paste` | Mix Paste | Ctrl+Shift+V | Mix the clipboard over the audio at the playhead. |
| `edit.paste_new` | Paste to New File | Ctrl+Alt+V | Create a new file from the clipboard. |
| `edit.delete` | Delete | Del | Delete the selection. In Multitrack every selected clip goes and the space it occupied stays; selected empty space closes up instead (there is nothing in it to remove). |
| `edit.ripple_delete` | Ripple Delete | Shift+Del | Delete the selected clips and close the gap they leave: the later clips of their track pull left. Selected empty space closes the same way, whichever key pressed it. |
| `edit.crop` | Crop | Ctrl+T | Keep only the selection. |
| `edit.select_all` | Select All | Ctrl+A | Select the whole file or session. |
| `edit.deselect` | Deselect All | Ctrl+Shift+A | Clear the selection. |
| `edit.insert_silence` | Insert Silence |  | Insert silence at the playhead. |
| `edit.convert` | Convert Sample Type | Shift+T | Change sample rate, channels or bit depth. |
| `edit.preferences` | Preferences | Ctrl+Shift+K | The Preferences window: General, Appearance, Audio Hardware, Multitrack (keyframe and handle sizes), Spectral Displays and more. |
| `tool.direct_selection` | Direct Selection Tool | A | The white arrow: keyframes show their curve handles. Drag a handle to bend the curve, Alt+drag a handle to move it alone, Alt+drag a keyframe to pull out new handles, Alt+click a keyframe to add or remove its handles. |
| `keyframes.delete` | Delete Selected Keyframes | Del | Remove the selected keyframes (click a keyframe to select it; Shift or Ctrl adds to the selection). |
| `keyframes.deselect` | Deselect Keyframes | Esc | Clear the keyframe selection. |
| `session.convert_for_audition` | Convert Curves for Audition |  | Turn curved keyframes into ordinary keyframes and shaped fades into the clip volume envelope, so a .sesx file holds the session exactly (one Undo takes it back). |
| `view.spectral_log` | Logarithmic Spectral Scale |  | Switch the Spectral Frequency Display between a linear and a logarithmic frequency scale. |
| `view.spectral_pitch` | Show Spectral Pitch Display |  | Show or hide the Spectral Pitch Display (notes on the scale, the detected pitch as a blue line). |
| `files.play` | Play Selected File |  | Play (or stop) the selected file in the Files panel's own preview player; never moves the editor playhead. |
| `files.loop` | Loop File Playback |  | Loop the Files panel's independent preview player. |
| `files.autoplay` | Auto-Play Files |  | Play each file in the file browser as it is selected, without moving the playhead. |
| `marker.add` | Add Marker | M | Add a marker at the playhead (or a range marker for the selection). |
| `marker.next` | Go to Next Marker | PgDn | Move the playhead to the next marker (wraps around). |
| `marker.previous` | Go to Previous Marker | PgUp | Move the playhead to the previous marker (wraps around). |
| `marker.rename` | Rename Marker... |  | Rename the marker nearest the playhead. |
| `marker.delete` | Delete Marker |  | Delete the marker nearest the playhead. |
| `marker.export` | Export Markers... |  | Save markers as a small CSV file (name, start, duration). |
| `marker.import` | Import Markers... |  | Add markers from a CSV file with name, start and duration columns. |
| `transport.play` | Play / Stop | Space | Start or stop playback. |
| `transport.pause` | Pause |  | Pause playback and keep the playhead where it is. |
| `transport.record` | Record | Shift+Space | Record from the input device. |
| `transport.loop` | Toggle Loop |  | Loop the selection (or the whole file) during playback. |
| `transport.play_selection` | Play Selection |  | Play only the selected range, looping until stopped. |
| `transport.return_play` | Return to Start and Play |  | Move the playhead to the beginning and play. |
| `transport.to_start` | Playhead to Start | Home | Move the playhead to the start. |
| `transport.to_end` | Playhead to End | End | Move the playhead to the end. |
| `view.waveform` | Waveform Editor | 8 | Switch to the Waveform editor. |
| `view.multitrack` | Multitrack Editor | 9 | Switch to the Multitrack editor. |
| `view.mixer` | Mixer |  | Show the Mixer. |
| `view.spectral` | Spectral Frequency Display | Shift+D | Show or hide the spectral display. |
| `view.pitch_display` | Spectral Pitch Display |  | Show or hide the pitch of the sound over time (Waveform Editor). |
| `view.show_rms` | Show RMS in Waveform |  | Show the RMS level of the sound as a lighter band inside the waveform (Waveform and Multitrack editors). |
| `window.workspace_reset` | Reset Workspace to Saved Layout |  | Put the panels of the current workspace back where they were saved. |
| `window.workspace_save` | Save Changes to this Workspace |  | Keep the current panel arrangement as this workspace. |
| `view.zoom_in` | Zoom In | = | Zoom in on time. |
| `view.zoom_out` | Zoom Out | - | Zoom out on time. |
| `view.zoom_full` | Zoom Out Full | \ | Show the whole file or session. |
| `view.zoom_selection` | Zoom to Selection |  | Fit the selection in the view. |
| `view.envelopes` | Show Clip Volume Envelopes |  | Show or hide the yellow volume lines on clips. |
| `view.pan_envelopes` | Show Clip Pan Envelopes |  | Show or hide the blue pan lines on clips (click to add a point, drag to move, double-click to remove). |
| `window.clip_effects` | Clip Effects |  | Show the Effects Rack for the selected clip. |
| `window.track_effects` | Track Effects |  | Show the Effects Rack for the selected track. |
| `panel.undock` | Undock Panel |  | Move the current panel (the one last clicked in) to a window of its own. |
| `panel.undock_group` | Undock Panel Group |  | Move the current panel's whole group to a window of its own. |
| `panel.move_next` | Move Panel to the Next Group |  | Move the current panel into the next panel group (as the panel menu's Move To does). |
| `panel.float` | Float Panel |  | Float the current panel over the main window. |
| `panel.dock` | Dock Panel |  | Put the current panel back in the main window, where it usually lives. |
| `panel.close` | Close Panel |  | Close the current panel (the Window menu shows it again). |
| `panel.close_others` | Close Other Panels in Group |  | Close every other panel in the current panel's group. |
| `panel.maximize` | Maximize Panel Group | ` | Show only the current panel's group (the editor alone for the editor); again to put everything back. |
| `tool.move` | Move Tool | V | Move clips in Multitrack. |
| `tool.razor` | Razor Tool | R | Split clips where you click (Shift splits all tracks). |
| `tool.slip` | Slip Tool | Y | Slide the audio inside a clip. |
| `tool.time` | Time Selection Tool | T | Select a time range. |
| `tool.marquee` | Marquee Selection Tool | E | Spectral display: drag a rectangle of time and frequency; drag inside it to move it, drag its edges to resize it. |
| `tool.lasso` | Lasso Selection Tool | D | Spectral display: draw a free-form selection of time and frequency. |
| `tool.brush` | Paintbrush Selection Tool | P | Spectral display: paint a selection (Shift adds to it). |
| `tool.spot_heal` | Spot Healing Brush Tool | B | Spectral display: paint over a click or noise to heal it away. |
| `spectral.silence` | Silence Spectral Selection |  | Remove the sound inside the spectral selection. |
| `spectral.heal` | Heal Spectral Selection |  | Replace the sound inside the spectral selection with the level around it. |
| `spectral.deselect` | Deselect Spectral Selection |  | Clear the spectral selection. |
| `spectral.invert` | Select Inverse (Spectral) |  | Select the other frequencies over the same time range as the spectral selection. |
| `spectral.attenuate` | Attenuate Spectral Selection |  | Turn the selected frequencies down by 12 dB. |
| `spectral.select_all` | Select All Frequencies |  | Select the whole time and frequency range of the spectral display. |
| `view.toggle_metronome` | Toggle Metronome |  | Show or hide the metronome row in Multitrack (its clicks play with the session). |
| `view.toggle_clip_stretch` | Toggle Global Clip Stretching |  | Show stretch handles on every clip's top corners; drag them to change a clip's length (the % shows the new length). |
| `view.toggle_snapping` | Toggle Snapping |  | Snap clips, drops and the playhead to the chosen targets: clip starts and ends, markers, the ruler's time marks, the playhead and the session start (the magnet's menu in the Multitrack Tools corner picks them). |
| `view.multitrack_tools` | Multitrack Tools |  | Show or hide the Multitrack Tools in the multitrack view's corner (header views, metronome, stretching, snapping with its targets, auto-scroll). |
| `view.toggle_auto_scroll` | Toggle Playback Auto-Scroll |  | Keep the playhead in view while playing. |
| `view.theme_toggle` | Next Colour Theme |  | Switch to the next colour theme (AudioCraft, Audition Dark, then the PhotoCraft and VectorCraft themes). |
| `view.track_header_io` | Track Headers: Inputs/Outputs |  | Show each track's input and output in its header. |
| `view.track_header_fx` | Track Headers: Effects |  | Show each track's effects in its header. |
| `view.track_header_sends` | Track Headers: Sends |  | Show each track's send in its header. |
| `view.track_header_eq` | Track Headers: EQ |  | Show each track's EQ in its header (the pencil opens the Track EQ). |
| `view.spectral_zoom_reset` | Reset Frequency Zoom |  | Show the whole frequency range in the spectral display. |
| `clip.split` | Split at Playhead | Ctrl+K | Split the selected clip (or all clips) at the playhead. |
| `clip.split_markers` | Split Clips at Markers |  | Split every clip that crosses a marker. |
| `clip.duplicate` | Duplicate Clip | Ctrl+D | Copy the selected clip to start just after itself. |
| `clip.fade_in` | Fade Selected Clip In |  | Apply a 0.25 s fade at the start of the selected clip. |
| `clip.fade_out` | Fade Selected Clip Out |  | Apply a 0.25 s fade at the end of the selected clip. |
| `clip.crossfade` | Crossfade with Next Clip |  | Turn the overlap with the next clip into a balanced crossfade. |
| `clip.mixdown_new` | Mixdown Session to New File |  | Render the session into a new file. |
| `track.add_stereo` | Add Stereo Track |  | Add a stereo track to the session. |
| `track.add_bus` | Add Stereo Bus Track |  | Add a bus track: other tracks' sends and outputs can feed it (their Sends view and output menu), and it goes on to the Master with its own effects and fader. |
| `track.add_mono` | Add Mono Track |  | Add a mono track to the session. |
| `track.add_below` | Add Stereo Track Below |  | Add a new stereo track right below the selected track. |
| `track.minimize` | Minimize or Restore Track |  | Fold the selected track to its header, or open it again. |
| `track.height_small` | Track Height: Small |  | Make the selected track small. |
| `track.height_medium` | Track Height: Medium |  | Make the selected track medium height. |
| `track.height_large` | Track Height: Large |  | Make the selected track large. |
| `window.script` | Script |  | Show or hide the Script window, where you and an AI assistant write and run scripts that change the whole session in one go. |
| `script.run` | Run Script | Ctrl+Enter | Run the Script window's script on the session: its changes are one undo step named after it. The shortcut shows the window first when it is closed. |
| `script.trial` | Trial Run Script | Ctrl+Shift+Enter | Run the Script window's script without changing anything: it lists what would change. |
| `script.new` | New Script |  | Start a new, empty script in the Script window (asks first when yours is not saved). |
| `script.open` | Open Script... |  | Open a .luau script file in the Script window. |
| `script.save` | Save Script |  | Save the Script window's script in the Scripts folder (asks for a name the first time); it then shows under Multitrack > Scripts. |
| `script.save_as` | Save Script As... |  | Save the Script window's script under a new name in the Scripts folder. |
| `script.rename` | Rename Script... |  | Rename the saved script open in the Script window. |
| `script.delete` | Delete Script... |  | Delete the saved script open in the Script window (asks first; it is deleted for good). |
| `script.open_folder` | Open Scripts Folder |  | Show the folder the saved scripts are in. |
| `script.help` | Script Help |  | Show the script API, with examples, in the Script window (searchable). |
| `script.find` | Find in Script |  | Find text in the Script window's script (Ctrl+F while typing in it; Enter or F3 finds the next). |
| `script.take_assistant` | Take the Assistant's Version |  | Use the script the assistant put beside yours (Ctrl+Z in the editor brings yours back). |
| `script.keep_mine` | Keep My Script |  | Keep your script; the version the assistant put beside it goes. |
| `script.stop` | Stop Script |  | Stop the script that is running (one an AI assistant runs): nothing of it is applied. |
| `track.group` | Group Tracks | Ctrl+Shift+G | Put the picked tracks (or the current track) in a new track group: a folder with its own header row that folds them away. They come together at the first one's place. A group never changes the sound by itself. |
| `track.ungroup` | Ungroup Tracks |  | Take the current track's group apart; its tracks stay where they are. |
| `track.group_fold` | Fold or Unfold Group |  | Fold the current track's group into its header row (which shows its clips small), or open it again. A view change: not an undo step, saved with the session. |
| `track.group_fold_all` | Fold or Unfold All Groups |  | Fold every track group, or open them all when all are folded (Alt+click a group's arrow does the same). |
| `track.group_delete` | Delete Group... |  | Delete the current track's group; asks whether its tracks go too (they stay unless you say so). |
| `track.height_to_all` | Same Height for All Tracks |  | Give every track the selected track's height (and its automation lane's height when that lane is open); minimized and hidden tracks take it for when they are opened. Also: double-click a track's bottom border. |
| `diagnostics.scan` | Diagnostics: Scan |  | Scan the current file for the problem chosen in the Diagnostics panel (clicks, clipping, silence or audio). |
| `diagnostics.repair_all` | Diagnostics: Repair All |  | Repair, delete or mark everything the last Diagnostics scan found in the current file. |
| `track.duplicate` | Duplicate Track | Ctrl+Shift+D | Copy the selected track and all its clips. |
| `track.delete` | Delete Track |  | Remove the selected track and its clips. |
| `track.move_up` | Move Track Up |  | Move the selected track one place up. |
| `track.move_down` | Move Track Down |  | Move the selected track one place down. |
| `clip.match_loudness` | Match Clip Loudness |  | Set the gain of every clip on the selected track so they all play at the same average loudness. |
| `help.settings_folder` | Open Settings Folder |  | Show the folder where preferences, workspaces and recent files are kept. |
| `track.rename` | Rename Track... |  | Change the name of the selected track. |
| `track.mute_all` | Mute All Tracks |  | Mute or unmute every track at once, track groups included. |
| `track.solo_clear` | Clear All Solos |  | Turn off solo on every track and track group. |
| `view.volume_automation` | Show/Hide Volume Automation Lane | Alt+A | Use the chevron beside the Read selector to open or close the selected track's volume-automation lane. |
| `track.automation_point` | Add Volume Automation Point |  | Add a volume-automation point at the playhead on the selected track (or Master). |
| `track.automation_clear` | Clear Volume Automation |  | Remove every volume-automation point from the selected track (or Master). |
| `window.essential_sound` | Essential Sound | Shift+E | Show or hide the Essential Sound panel. |
| `window.effects_rack` | Effects Rack |  | Show the Effects Rack. |
| `rack.apply` | Apply Effects Rack |  | Process the current file (its selection, or all of it with Process: Entire File) with its Effects Rack, then clear the rack. |
| `rack.copy_effects` | Copy Effects |  | Copy the effects picked in the Effects Rack. |
| `rack.cut_effects` | Cut Effects |  | Copy the effects picked in the Effects Rack and take them out. |
| `rack.paste_effects` | Paste Effects |  | Add the copied effects to the Effects Rack shown. |
| `rack.remove_effects` | Remove Effects |  | Take the effects picked in the Effects Rack out. |
| `window.markers` | Markers |  | Show the Markers panel. |
| `window.amplitude_statistics` | Amplitude Statistics |  | Show peak, RMS and loudness numbers. |
| `window.frequency_analysis` | Frequency Analysis |  | Show the frequency spectrum. |
| `window.console` | Console |  | Show or hide the Console: everything AudioCraft reports (status messages, message boxes, AI assistant activity, warnings and errors from the program and its plug-ins), with a filter, Copy and Save As, and an optional daily log file. |
| `window.command_palette` | Command Palette | Ctrl+Shift+P | Search and run any command. |
| `process.invert` | Invert |  | Flip the polarity of the selection. |
| `process.reverse` | Reverse |  | Play the selection backwards. |
| `process.silence` | Silence |  | Replace the selection with silence. |
| `process.remove_dc` | DC Offset |  | Remove DC offset. |
| `process.gain` | Gain... | Ctrl+G | Raise or lower the selection by a number of dB. |
| `process.declip` | Repair Clipped Peaks |  | Rebuild flat-topped peaks from the audio around them. |
| `process.normalize` | Normalize |  | Raise the peak to a target level. |
| `process.fade_in` | Fade In |  | Fade in the selection. |
| `process.fade_out` | Fade Out |  | Fade out the selection. |
| `process.match_loudness` | Match Loudness |  | Set the loudness to a target in LUFS. |
| `process.stretch_pitch` | Stretch and Pitch |  | Time-stretch keeping pitch, pitch-shift keeping length, or varispeed. |
| `process.capture_noise_print` | Capture Noise Print |  | Learn the noise from the selection. |
| `process.noise_reduction` | Noise Reduction |  | Remove the captured noise. |
| `generate.tones` | Generate Tones |  | Insert a test tone. |
| `generate.speech` | Generate Speech... |  | Speak text into a new audio file using an installed voice (Windows SAPI, or espeak/flite on other systems). |
| `generate.dtmf` | Generate DTMF Tones |  | Insert telephone dial tones for a dial string. |
| `process.auto_heal` | Auto Heal Selection | Ctrl+U | Rebuild a short selection (click, cough) from the audio around it. |
| `process.fade_envelope` | Fade Envelope |  | Shape the level of the selection with a drawn curve. |
| `process.gain_envelope` | Gain Envelope |  | Change the gain across the selection with a drawn dB curve. |
| `process.delete_silence` | Delete Silence |  | Remove quiet passages. |
| `process.mark_audio` | Mark Audio |  | Add markers where sound starts after a pause. |
| `process.click_pop` | Click/Pop Eliminator |  | Find and redraw clicks and pops in the selection. |
| `process.phase_correction` | Automatic Phase Correction |  | Line up the right channel with the left. |
| `process.pitch_bender` | Pitch Bender |  | Bend pitch and speed from a start to an end value. |
| `window.plugin_manager` | Audio Plug-In Manager |  | List built-in and installed VST3/CLAP effects and scan for new ones. |
| `window.plugins` | Plug-ins |  | Show or hide the Plug-ins panel, where VST3 and CLAP effects open their own windows (docked at the right). |
| `plugins.pop_out` | Pop Out / Dock Plug-in Window |  | Move the front plug-in editor from the Plug-ins panel into its own floating window, or dock a floating one back. |
| `plugins.close_all` | Close All Plug-in Windows |  | Close every open VST3/CLAP editor; each plug-in keeps its settings. |
| `plugins.toggle_dock` | Dock Plug-in Windows in the Panel |  | Open VST3/CLAP editors in the Plug-ins panel, or in their own floating windows. |
| `effect.phaser` | Phaser |  | Sweeping all-pass phaser. |
| `effect.chorus_flanger` | Chorus/Flanger |  | Chorus or flanger in one effect. |
| `effect.analog_delay` | Analog Delay |  | Delay with a darkening, saturating feedback path. |
| `effect.echo` | Echo |  | Separate left/right echoes with tone control. |
| `effect.deesser` | DeEsser |  | Turn down harsh sibilance. |
| `effect.multiband_compressor` | Multiband Compressor |  | Three-band compressor. |
| `effect.dynamics_processing` | Dynamics Processing |  | Expander, compressor and limiter in one. |
| `effect.tube_modeled_compressor` | Tube-modeled Compressor |  | Compressor with warm saturation. |
| `effect.speech_volume_leveler` | Speech Volume Leveler |  | Even out spoken levels automatically. |
| `effect.channel_mixer` | Channel Mixer |  | Remix the left and right channels. |
| `effect.graphic_equalizer` | Graphic Equalizer |  | 10, 20 or 30 band graphic EQ. |
| `effect.notch_filter` | Notch Filter |  | Cut up to six narrow frequencies. |
| `effect.scientific_filter` | Scientific Filter |  | Butterworth low/high/band pass or band stop. |
| `effect.fft_filter` | FFT Filter |  | Draw any frequency response (linear phase). |
| `effect.studio_reverb` | Studio Reverb |  | Pre-delay, early reflections and a damped tail. |
| `effect.full_reverb` | Full Reverb |  | Studio reverb with stronger early reflections. |
| `effect.convolution_reverb` | Convolution Reverb |  | Reverb from impulse responses (rooms, halls, plate). |
| `effect.guitar_suite` | Guitar Suite |  | Compressor, distortion, tone and cabinet. |
| `effect.mastering` | Mastering |  | EQ, exciter, widener and loudness maximizer. |
| `effect.vocal_enhancer` | Vocal Enhancer |  | Clarity for male, female or music voices. |
| `effect.center_channel_extractor` | Center Channel Extractor |  | Keep or remove what is in the centre of the stereo image. |
| `effect.graphic_phase_shifter` | Graphic Phase Shifter |  | Shift the phase of each channel. |
| `effect.adaptive_noise_reduction` | Adaptive Noise Reduction |  | Removes steady noise it learns while playing. |
| `effect.denoise` | DeNoise |  | Gentle broadband noise reduction. |
| `effect.hiss_reduction` | Hiss Reduction |  | Reduce hiss above a frequency. |
| `effect.dereverb` | DeReverb |  | Reduce room reverberation. |
| `effect.automatic_click_remover` | Automatic Click Remover |  | Remove clicks and crackle in real time. |
| `generate.noise` | Generate Noise |  | Insert white, pink or brown noise. |
| `effect.amplify` | Amplify |  | Change the level. |
| `effect.parametric_eq` | Parametric Equalizer |  | Six-band EQ with a draggable curve. |
| `effect.simple_filter` | Simple Filter |  | Low/high/band pass, notch, peak and shelves. |
| `effect.compressor` | Single-band Compressor |  | Even out the dynamics. |
| `effect.hard_limiter` | Hard Limiter |  | Stop peaks above a ceiling. |
| `effect.noise_gate` | Noise Gate |  | Silence quiet parts. |
| `effect.dehummer` | DeHummer |  | Remove 50/60 Hz hum and harmonics. |
| `effect.delay` | Delay |  | Echo with feedback. |
| `effect.reverb` | Reverb |  | Room reverb. |
| `effect.chorus` | Chorus |  | Thicken with modulated delays. |
| `effect.flanger` | Flanger |  | Sweeping comb-filter effect. |
| `effect.distortion` | Distortion |  | Soft-clipping saturation. |
| `effect.stereo_expander` | Stereo Expander |  | Widen or narrow the stereo image. |
| `favorite.fade_in` | Favorite: Fade In |  | Cosine fade in. |
| `favorite.fade_out` | Favorite: Fade Out |  | Cosine fade out. |
| `favorite.normalize_0` | Favorite: Normalize to -0.1 dB |  | Normalize to -0.1 dB. |
| `favorite.normalize_3` | Favorite: Normalize to -3 dB |  | Normalize to -3 dB. |
| `favorite.reduce_rumble` | Favorite: Reduce Rumble |  | High-pass at 80 Hz. |
| `favorite.telephone` | Favorite: Telephone Voice |  | Band-limited telephone sound. |
| `favorite.podcast_voice` | Favorite: Podcast Voice |  | EQ, compression and limiting for speech. |
| `favorite.light_reverb` | Favorite: Light Reverb |  | A touch of room. |
| `help.shortcuts` | Keyboard Shortcuts |  | List the keyboard shortcuts. |
| `help.about` | About AudioCraft |  | Version information. |
| `file.open_append_new` | Open Append: To New... |  | Open several audio files one after another as one new file (converted to the first file's sample rate and channels). |
| `file.open_append_current` | Open Append: To Current... |  | Add audio files to the end of the current file (one Undo takes it back). |
| `file.open_selected` | Open in Waveform Editor |  | Open the file selected in the Files list in the Waveform editor. |
| `file.insert_selected` | Insert into Multitrack |  | Put the file selected in the Files list on a track at the playhead, creating a session when one is not open. |
| `file.close_selected` | Close Selected File |  | Close the file selected in the Files list, asking first if it has unsaved changes. |
| `transport.play_preroll` | Play with Pre-roll and Post-roll | Ctrl+Shift+Space | Play the selection (or from the playhead) with the pre-roll before it and the post-roll after it (Preferences > Playback and Recording). |
| `file.relink` | Relink Media... |  | Find media the session cannot find (offline files) or point any session file at another file: search a folder only, or it and every folder inside it, by name (optionally any audio extension, any case), or locate each file by hand. |
| `file.close_all` | Close All |  | Close every file and the session; anything unsaved is asked about first (Yes, Yes To All, No, No To All, Cancel). |
| `file.close_unused` | Close Unused Media |  | Close the files that no clip of the session uses. |
| `file.close_session_media` | Close Session and Its Media |  | Close the session and the files its clips use (files another open session uses stay open); unsaved changes are asked about first. The session opened last among the others becomes the one edited. |
| `file.next_session` | Switch to Next Open Session |  | Edit the next of the open sessions (in the order they were opened); the one edited now stays open as it is. A double-click on a session in the Files panel does the same for that session. |
| `file.save_selection_as` | Save Selection As... |  | Save only the selected range of the current file as a new WAV file. |
| `file.save_all` | Save All |  | Save every file and the session that have unsaved changes. |
| `file.revert` | Revert to Saved |  | Throw away the changes to the current file and load it again from disk (one Undo takes it back). |
| `file.reveal` | Reveal in Explorer |  | Show the current file (or the session) in the system file browser. |
| `edit.repeat_last` | Repeat Last Command | Ctrl+R | Run the last command again (a process, effect, favorite or generator). |
| `edit.copy_to_new` | Copy to New | Alt+Shift+C | Copy the selection into a new file. |
| `edit.select_view` | Select Current View |  | Select the time range that is showing. |
| `edit.select_to_start` | Select Playhead to Start | Shift+Home | Select from the start to the playhead. |
| `edit.select_to_end` | Select Playhead to End | Shift+End | Select from the playhead to the end. |
| `edit.select_track_clips` | Select All Clips in Selected Track |  | Select every clip of the selected track. |
| `edit.ripple_delete_clips` | Ripple Delete: Selected Clips |  | Delete the selected clips and pull the later clips of their tracks left to close the gap. Picked empty space closes the same way (this is also what Shift+Delete does). |
| `edit.ripple_delete_time` | Ripple Delete: Time Selection in All Tracks |  | Cut the time selection out of every track and pull everything after it left. |
| `edit.zero_cross_in` | Zero Crossings: Adjust Selection Inward |  | Move both ends of the selection inward to the nearest zero crossing (clean cuts without clicks). |
| `edit.zero_cross_out` | Zero Crossings: Adjust Selection Outward |  | Move both ends of the selection outward to the nearest zero crossing. |
| `edit.enable_left` | Enable Channels: Left |  | Turn editing of the left channel on or off (edits and effects leave a disabled channel alone). |
| `edit.enable_right` | Enable Channels: Right |  | Turn editing of the right channel on or off. |
| `edit.extract_mono` | Extract Channels to Mono Files |  | Make a mono file from each channel of the current file. |
| `edit.interpret_sample_rate` | Interpret Sample Rate... |  | Change the file's declared rate without resampling: the same samples now play faster or slower, changing pitch and duration. |
| `edit.frequency_band_splitter` | Frequency Band Splitter... |  | Split the file (or selection) into low, mid and high band files at adjustable crossovers. |
| `edit.keyboard_shortcuts` | Keyboard Shortcuts... | Alt+K | List the keyboard shortcuts. |
| `multitrack.insert_files` | Insert Files... |  | Open audio files and put them on the selected track and the ones under it, at the playhead. |
| `multitrack.bounce_track` | Bounce to New Track: Selected Track |  | Render the selected track (clips, effects, volume) into a new file on a new track. |
| `multitrack.bounce_selection` | Bounce to New Track: Time Selection |  | Render the time selection of the whole session into a new file on a new track. |
| `clip.trim_selection` | Trim to Time Selection |  | Cut the selected clip down to the time selection. |
| `clip.trim_start` | Trim Start to Playhead | Alt+[ | Move the selected clip's start to the playhead. |
| `clip.trim_end` | Trim End to Playhead | Alt+] | Move the selected clip's end to the playhead. |
| `clip.mute` | Mute Clip |  | Mute or unmute the selected clip. |
| `clip.edit_source` | Edit Source File |  | Open the selected clip's file in the Waveform Editor. |
| `clip.edit_original` | Edit Original |  | Open the selected clip's original file in the default application for its file type. |
| `view.zoom_in_amp` | Zoom In Amplitude | Alt+= | Make the waveform taller. |
| `view.zoom_out_amp` | Zoom Out Amplitude | Alt+- | Make the waveform shorter. |
| `view.zoom_reset_amp` | Reset Amplitude Zoom |  | Show the waveform at its normal height. |
| `file.export_video` | Export Video with Mix... |  | Write the video shown in the Video panel with the current mix as its sound (the multitrack mixdown, or the open file in the Waveform Editor). A window sets the sound's From and To (the selection, or the whole sound) and the picture's From and To (the same times, or a range of its own); the video is as long as its picture. A picture that starts at the beginning is copied as it is; a later start is encoded again so it begins on the exact frame. |
| `file.export_file` | Export Audio File... | Ctrl+Shift+E | Export the current file: name, folder, format (WAV, AIFF, FLAC, MP3, AAC), sample rate, channels, bit depth and metadata. |
| `file.export_mixdown_selection` | Export Multitrack Mixdown: Time Selection... |  | Export the session's time selection as one audio file, with format and sample type choices. |
| `file.export_settings` | Export Application Settings... |  | Save the preferences, workspaces, favorites and other settings into one file (to move them to another computer). |
| `file.import_settings` | Import Application Settings... |  | Load settings saved with Export Application Settings. |
| `process.doppler` | Doppler Shifter (process)... |  | Make the selection sound like it passes by in a straight line or circles around you. |
| `process.sound_remover` | Sound Remover (process)... |  | Learn a sound from a selection, then remove it from the file. |
| `help.manual` | AudioCraft Help | F1 | A short guide to the editors, the panels and where to find each command. |
| `window.new_window` | New Window |  | Open a new, empty window for panels; add panels to it with its Add Panel menu. Closing it docks its panels back. |
| `window.dock_all` | Dock All Windows |  | Put the panels of every separate window back into the main window. |
| `help.search` | Search Help |  | Search every command by name and description; pick one to run it or read its help. |
| `transport.record_ready` | Record (Ready) | Shift+Space | Get recording ready on the armed tracks (or the open file); recording starts when you press Play. Pressing it while playing punches in at once. |
| `midi.test_note` | Send Test Note to MIDI Out |  | Play a short middle C on the MIDI output chosen in Preferences > Audio Hardware, to check it is connected (the MIDI Out light flashes). |
| `midi.rescan` | Rescan MIDI Devices |  | Close the MIDI input and output and open them again: for a MIDI device plugged in after AudioCraft started. |
| `edit.export_shortcut_set` | Export Shortcut Set... |  | Write the shortcuts in use now to a file, as a named set, to use on another computer or share. |
| `edit.import_shortcut_set` | Import Shortcut Set... |  | Read a shortcut set exported from AudioCraft and switch to it; it is kept with your other sets. |
| `video.convert_color` | Convert Video Preview to Rec.709 |  | Re-decode the video's preview frames converted from wide-gamut / HDR colour to standard Rec.709. |
| `edit.clipboard_1` | Set Current Clipboard 1 |  | Use clipboard 1 for Cut, Copy and Paste (each of the five clipboards keeps its own audio). |
| `edit.clipboard_2` | Set Current Clipboard 2 |  | Use clipboard 2 for Cut, Copy and Paste. |
| `edit.clipboard_3` | Set Current Clipboard 3 |  | Use clipboard 3 for Cut, Copy and Paste. |
| `edit.clipboard_4` | Set Current Clipboard 4 |  | Use clipboard 4 for Cut, Copy and Paste. |
| `edit.clipboard_5` | Set Current Clipboard 5 |  | Use clipboard 5 for Cut, Copy and Paste. |
| `metronome.beats_2` | Metronome: 2 Beats per Bar |  | Accent every second click. |
| `metronome.beats_3` | Metronome: 3 Beats per Bar |  | Accent every third click (3/4). |
| `metronome.beats_4` | Metronome: 4 Beats per Bar |  | Accent every fourth click (4/4). |
| `metronome.beats_6` | Metronome: 6 Beats per Bar |  | Accent every sixth click (6/8). |
| `metronome.tempo_up` | Metronome: Faster Tempo |  | Raise the session tempo by 5 BPM (up to 300). |
| `metronome.tempo_down` | Metronome: Slower Tempo |  | Lower the session tempo by 5 BPM (down to 20). |
| `clip.gain_up` | Clip Gain +1 dB |  | Raise the selected clips' gain by 1 dB. |
| `clip.gain_down` | Clip Gain -1 dB |  | Lower the selected clips' gain by 1 dB. |
| `clip.gain_reset` | Reset Clip Gain |  | Set the selected clips' gain back to 0 dB. |
| `clip.bring_front` | Bring Clip to Front |  | Draw and play the selected clip on top of clips it overlaps on its track. |
| `clip.group` | Group Clips |  | Group the selected clips: they then select, move and delete together. |
| `clip.ungroup` | Ungroup Clips |  | Take the selected clips out of their group. |
| `tracks.show_all` | Show All Tracks |  | Show every track in the Editor (Tracks panel). |
| `tracks.hide_all` | Hide All Tracks |  | Hide every track from the Editor; hidden tracks still play. |
| `tracks.only_selected` | Show Only Selected Track |  | Hide every track except the selected one. |
| `tracks.hide_empty` | Hide Empty Tracks |  | Hide tracks that hold no clips. |
| `clip.fade_in_remove` | Remove Fade In |  | Take the fade-in off the selected clips. |
| `clip.fade_out_remove` | Remove Fade Out |  | Take the fade-out off the selected clips. |
| `effect.dynamics_extra` | Dynamics Classic |  | AudioCraft's original Dynamics. It sounds about the same as Dynamics as it opens; with a low limit or a lot of make-up it is up to about 4 dB louder, as its limit clips the peaks instead of limiting them. |
| `effect.dynamics_processing_extra` | Dynamics Processing Classic |  | AudioCraft's original Dynamics Processing. It sounds about the same as Dynamics Processing as it opens; once the settings are changed it is louder: a few dB with a low limit or a lot of make-up (its limit clips instead of limiting), and much more with a high Expander Below (its expander is gentler). |
| `effect.hard_limiter_extra` | Hard Limiter Classic |  | AudioCraft's original limiter. It does not look ahead, so it adds no delay, but it holds loud peaks down at once and can sound harsher. |
| `effect.multiband_compressor_extra` | Multiband Compressor Classic |  | AudioCraft's original three-band compressor. It sounds about 3 dB quieter than Multiband Compressor. |
| `effect.single_band_compressor_extra` | Single-band Compressor Classic |  | AudioCraft's original compressor. It sounds about the same as Single-band Compressor as it opens; once the settings are changed it can differ by a few dB, mostly louder with a slow attack or a low threshold. |
| `effect.tube_modeled_compressor_extra` | Tube-modeled Compressor Classic |  | AudioCraft's original tube compressor. Has a Drive setting for tube warmth; sounds about 5 dB louder than Tube-modeled Compressor. |
| `effect.analog_delay_extra` | Analog Delay Classic |  | AudioCraft's original analog delay. Its Tone moves smoothly instead of in three steps, and it sounds about 6 dB louder than Analog Delay. |
| `effect.delay_extra` | Delay Classic |  | AudioCraft's original delay. The dry sound stays at full level as Mix goes up, so it sounds about 3 dB louder than Delay. |
| `effect.fft_filter_extra` | FFT Filter Classic |  | AudioCraft's original FFT filter. It follows the curve with a shorter filter, so it delays the sound less. |
| `effect.graphic_equalizer_extra` | Graphic Equalizer Classic |  | AudioCraft's original graphic equalizer. Its bands are shaped differently, so neighbouring sliders add up differently than in Graphic Equalizer. |
| `effect.parametric_equalizer_extra` | Parametric Equalizer Classic |  | AudioCraft's original parametric equalizer. Its high-pass and low-pass follow their Q setting. |
| `effect.chorus_extra` | Chorus Classic |  | AudioCraft's original chorus: one voice instead of three, about 4 dB louder than Chorus. |
| `effect.chorus_flanger_extra` | Chorus/Flanger Classic |  | AudioCraft's original Chorus/Flanger. It sounds about 4 dB louder than Chorus/Flanger. |
| `effect.flanger_extra` | Flanger Classic |  | AudioCraft's original flanger, with narrower stereo movement than Flanger. |
| `effect.phaser_extra` | Phaser Classic |  | AudioCraft's original phaser. It sounds slightly louder than Phaser. |
| `effect.adaptive_noise_reduction_extra` | Adaptive Noise Reduction Classic |  | AudioCraft's original noise reduction. It takes away more noise than Adaptive Noise Reduction and has a Noise Reduction amount. |
| `effect.automatic_click_remover_extra` | Automatic Click Remover Classic |  | AudioCraft's original click remover, with its own way of finding and mending clicks. It delays the sound less. |
| `effect.denoise_extra` | DeNoise Classic |  | AudioCraft's original DeNoise. It takes away more noise than DeNoise. |
| `effect.dereverb_extra` | DeReverb Classic |  | AudioCraft's original DeReverb, with a Reduce By setting and its own method. |
| `effect.hiss_reduction_extra` | Hiss Reduction Classic |  | AudioCraft's original hiss reduction. It works only above its Above frequency, so the lower sound is left alone. |
| `effect.convolution_reverb_extra` | Convolution Reverb Classic |  | AudioCraft's original convolution reverb, with its own five rooms (the cathedral rings for 6 seconds). It delays the sound more, which playback makes up for. |
| `effect.full_reverb_extra` | Full Reverb Classic |  | AudioCraft's original full reverb. It sounds about 2 dB louder than Full Reverb. |
| `effect.reverb_extra` | Reverb Classic |  | AudioCraft's original reverb. Has a Width setting; sounds a little louder than Reverb. |
| `effect.studio_reverb_extra` | Studio Reverb Classic |  | AudioCraft's original studio reverb, with a different room sound than Studio Reverb. |
| `effect.surround_reverb_extra` | Surround Reverb Classic |  | AudioCraft's original surround reverb, with a different room sound than Surround Reverb. |
| `effect.guitar_suite_extra` | Guitar Suite Classic |  | AudioCraft's original guitar suite. Has a Tone setting and its own amp sound, about 8 dB louder than Guitar Suite. |
| `effect.mastering_extra` | Mastering Classic |  | AudioCraft's original mastering chain. It sounds about 2 dB louder than Mastering. |
| `effect.vocal_enhancer_extra` | Vocal Enhancer Classic |  | AudioCraft's original vocal enhancer. It sounds about 5 dB louder than Vocal Enhancer. |
| `rack.use_extra_version` | Use the Classic Version |  | Replace the picked rack effect with its Classic (AudioCraft's original version), every setting and automation lane carried over. One undo step. |
