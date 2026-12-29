//! RemnantScreens desktop app (Tauri). The engine lives in `remnant-core`;
//! this crate wires it to the windows.
//!
//! - `state`: what the app keeps in memory and this computer's settings.
//! - `commands`: what the web UI can ask for (library, hymns, settings).
//! - `appearance`: backgrounds, the default slide, transitions, and access
//!   to the library's pictures, videos and fonts.
//! - `live`: what is on the sanctuary screen, Go live, Next and Previous.
//! - `schedules`: the open schedule and its templates.
//! - `packs`: one schedule and its files as one file, and running from one.
//! - `output_window`: the sanctuary output window and the display watcher.
//! - `sync`: safety checks for a library shared between computers.
//! - `log`: the app's own log file, for problem reports.
//! - `crash`: opt-in crash reports through Sentry.
//! - `bible`: Bible versions from API.Bible (0.10.0).
//! - `features`: the Sabbath morning check and the service log (0.10.0).
//! - `speaker`: the speaker view on a third display or a tablet (0.10.0).
//! - `recovery`: picking up after a surprise close, and the library backup
//!   before an update (0.10.0).

mod appearance;
mod auto_fill;
mod bible;
mod commands;
mod content;
mod crash;
mod features;
mod freeform;
mod live;
mod log;
mod media;
mod output_window;
mod packs;
mod recovery;
mod remote;
mod reports;
mod schedules;
mod speaker;
mod state;
mod sync;
mod updates;
mod window_size;
mod writings;
mod youtube;

use remnant_core::library::Library;
use tauri::{Manager, RunEvent, WindowEvent};

use crate::output_window::STUDIO;
use crate::state::{load_library, AppState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().plugin(tauri_plugin_dialog::init());

    // macOS needs the standard app menu for Quit and for copy and paste in
    // text boxes. Other systems get no menu bar, so the sanctuary window
    // never shows one.
    #[cfg(target_os = "macos")]
    let builder = builder.menu(tauri::menu::Menu::default);

    builder
        .setup(|app| {
            if let Ok(log_dir) = app.path().app_log_dir() {
                log::init(&log_dir);
            }
            let config_dir = app.path().app_config_dir()?;
            let state = AppState::new(config_dir.join("computer-settings.json"));
            {
                let mut inner = state.lock();
                if let Some(path) = inner.computer.library_path.clone() {
                    if let Ok(library) = Library::open(&path) {
                        // A newer version backs the library up before it
                        // reads or changes anything in it.
                        if let Some(dir) = recovery::backups_dir(app.handle()) {
                            recovery::backup_if_updated(&mut inner, library.root(), &dir);
                            if let Err(e) = state.save_computer_settings(&inner) {
                                log::warn(&format!("could not save computer settings: {e}"));
                            }
                        }
                        appearance::allow_library_files(app.handle(), library.root());
                        features::remove_old_log_days(library.root().to_path_buf());
                        load_library(&mut inner, library);
                    }
                }
                // After a surprise close, the schedule opens again.
                recovery::start(&mut inner, recovery::file_in(&config_dir));
                // The maintainer's choice: the screen starts on the default slide.
                live::start_on_default_slide(&mut inner);
                // Restore the output on the saved display; the watcher opens
                // it once the display is found (and never on the studio screen).
                inner.output_wanted = inner.computer.sanctuary_display.is_some();
                // Crash reports only after the operator said yes here.
                crash::set_enabled(inner.computer.crash_reports == Some(true));
            }
            app.manage(state);
            if let Some(studio) = app.get_webview_window(STUDIO) {
                window_size::restore(app.handle(), &studio);
            }
            packs::clear_at_start(app.handle());
            #[cfg(target_os = "macos")]
            if let Some(studio) = app.get_webview_window(STUDIO) {
                let _ = output_window::macos::disallow_full_screen(&studio);
            }
            output_window::start_watcher(app.handle().clone());
            let remote = app.state::<AppState>().lock().computer.remote.clone();
            remote::start(app.handle(), &remote);
            bible::start(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the studio window quits the app, output window included.
            if window.label() == STUDIO {
                if let WindowEvent::Resized(_) = event {
                    window_size::resized(window.app_handle());
                }
                if let WindowEvent::CloseRequested { api, .. } = event {
                    // Keep the window's size for the next start (this
                    // computer only), before it goes.
                    window_size::remember(window.app_handle());
                    // An open pack with changes not saved asks first.
                    if packs::quit_needs_asking(window.app_handle()) {
                        api.prevent_close();
                        packs::ask_before_quit(window.app_handle());
                        return;
                    }
                    window.app_handle().exit(0);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_overview,
            commands::set_sanctuary_display,
            commands::open_output,
            commands::close_output,
            commands::choose_library,
            commands::save_church_settings,
            commands::save_sample_hymn,
            commands::backup_library,
            commands::set_crash_reports,
            commands::import_hymnal,
            commands::search_hymns,
            commands::get_hymn,
            commands::get_hymn_text,
            commands::save_hymn,
            commands::delete_hymn,
            commands::lookup_bible,
            commands::bible_outline,
            commands::locate_bible,
            live::get_presentation,
            live::go_live,
            live::step,
            live::step_item,
            live::go_to_verse,
            live::live_control,
            live::get_live_view,
            live::get_live,
            live::set_rehearsal,
            bible::get_bible_settings,
            bible::save_bible_key,
            bible::test_bible_key,
            bible::set_default_bible,
            bible::set_offered_bibles,
            bible::fetch_passage,
            features::get_features,
            features::save_features,
            features::add_log_note,
            features::service_log_days,
            features::get_service_log,
            features::save_service_log,
            features::sabbath_check,
            speaker::get_speaker_view,
            speaker::get_speaker,
            speaker::set_speaker,
            speaker::set_speaker_message,
            remote::set_words_on_phones,
            remote::get_words_on_phones,
            remote::words_qr,
            remote::save_words_qr,
            remote::get_remote,
            remote::set_remote,
            remote::new_remote_pin,
            remote::remote_qr,
            remote::save_remote_qr,
            appearance::get_look,
            appearance::save_look,
            appearance::bring_in_file,
            appearance::remove_font,
            schedules::list_schedules,
            schedules::new_schedule,
            schedules::open_schedule,
            schedules::save_schedule,
            schedules::save_as_template,
            schedules::duplicate_template,
            schedules::rename_template,
            schedules::rename_schedule,
            schedules::delete_template,
            schedules::delete_schedule,
            schedules::item_uses,
            schedules::close_schedule,
            schedules::get_schedule,
            auto_fill::get_auto_fill,
            auto_fill::save_auto_fill,
            auto_fill::read_auto_fill_sheet,
            auto_fill::auto_fill_plan,
            content::search_songs,
            content::get_song_text,
            content::save_song,
            content::add_song_files,
            content::get_announcements,
            content::save_announcements,
            content::get_announcement_list,
            content::save_announcement_list,
            content::get_sermon_template,
            content::save_sermon_template,
            content::sermon_preview,
            content::titled_preview,
            content::announcement_preview,
            freeform::list_freeform,
            freeform::get_freeform,
            freeform::save_freeform,
            freeform::create_freeform,
            freeform::duplicate_freeform,
            freeform::rename_freeform,
            freeform::delete_freeform,
            freeform::default_slide_page,
            freeform::freeform_uses,
            writings::list_writings,
            writings::writing_books,
            writings::get_writing_text,
            writings::save_writing,
            writings::delete_writing,
            writings::open_readings_lookup,
            updates::check_for_update,
            updates::open_update_page,
            media::list_media,
            media::delete_media,
            media::add_media_files,
            media::add_youtube_link,
            media::read_youtube_link,
            media::read_pdf,
            media::start_deck,
            media::add_deck_page,
            media::finish_deck,
            media::cancel_deck,
            media::media_control,
            media::get_media_volume,
            reports::ccli_report,
            reports::save_ccli_report,
            reports::save_problem_report,
            reports::open_problem_page,
            reports::open_guides_page,
            reports::open_bulletin_template,
            auto_fill::note_studio_problem,
            sync::download_files,
            packs::pack_schedule,
            packs::open_pack,
            packs::save_pack,
            packs::close_pack,
            packs::quit_app,
            recovery::take_pick_up,
            recovery::get_auto_backups,
            recovery::show_auto_backups,
        ])
        .build(tauri::generate_context!())
        .expect("error while running RemnantScreens")
        .run(|app, event| {
            // Quit from the menu (or the Dock) with an open pack's changes
            // not saved asks first, as closing the window does.
            if let RunEvent::ExitRequested {
                code: None, api, ..
            } = &event
            {
                if packs::quit_needs_asking(app) {
                    api.prevent_exit();
                    packs::ask_before_quit(app);
                    return;
                }
            }
            // However the app quits, keep the studio window's size for the
            // next start (on this computer only).
            if let RunEvent::ExitRequested { .. } = &event {
                window_size::remember(app);
            }
            // However the app quits, take this computer's "open" marker
            // away from the schedule.
            if let RunEvent::Exit = event {
                if let Some(state) = app.try_state::<AppState>() {
                    sync::release(&state.lock());
                }
                // A normal quit: the next start doesn't pick anything up.
                recovery::finish();
            }
        });
}
