use gtk::prelude::*;
use gtk::{glib, Application, ApplicationWindow, Box, Button, FileChooserDialog, Label, ListBox, Orientation, ResponseType};
use gio::prelude::*;
use std::collections::HashMap;
use std::path::PathBuf;

mod audio_player;
mod playlist;

use audio_player::AudioPlayer;
use playlist::Playlist;

const APP_ID: &str = "org.gtkamp.GtkAmp";

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("GTK Amp")
        .default_width(600)
        .default_height(400)
        .build();

    let main_box = Box::new(Orientation::Vertical, 5);
    main_box.set_margin_top(10);
    main_box.set_margin_bottom(10);
    main_box.set_margin_start(10);
    main_box.set_margin_end(10);

    let playlist = Playlist::new();
    let audio_player = AudioPlayer::new();

    let controls_box = Box::new(Orientation::Horizontal, 5);

    let add_files_button = Button::with_label("Add Files");
    let play_button = Button::with_label("Play");
    let pause_button = Button::with_label("Pause");
    let stop_button = Button::with_label("Stop");

    controls_box.append(&add_files_button);
    controls_box.append(&play_button);
    controls_box.append(&pause_button);
    controls_box.append(&stop_button);

    let current_song_label = Label::new(Some("No song selected"));
    current_song_label.set_halign(gtk::Align::Start);

    let playlist_box = playlist.get_widget();

    main_box.append(&controls_box);
    main_box.append(&current_song_label);
    main_box.append(&playlist_box);

    let window_weak = window.downgrade();
    let playlist_weak = playlist.downgrade();

    add_files_button.connect_clicked(move |_| {
        if let (Some(window), Some(playlist)) = (window_weak.upgrade(), playlist_weak.upgrade()) {
            show_file_chooser(&window, &playlist);
        }
    });

    let playlist_weak = playlist.downgrade();
    let audio_player_weak = audio_player.downgrade();
    let current_song_label_weak = current_song_label.downgrade();

    play_button.connect_clicked(move |_| {
        if let (Some(playlist), Some(audio_player), Some(label)) =
            (playlist_weak.upgrade(), audio_player_weak.upgrade(), current_song_label_weak.upgrade()) {
            if let Some(current_song) = playlist.get_current_song() {
                audio_player.play(&current_song);
                if let Some(filename) = current_song.file_name() {
                    label.set_text(&format!("Playing: {}", filename.to_string_lossy()));
                }
            }
        }
    });

    let audio_player_weak = audio_player.downgrade();
    pause_button.connect_clicked(move |_| {
        if let Some(audio_player) = audio_player_weak.upgrade() {
            audio_player.pause();
        }
    });

    let audio_player_weak = audio_player.downgrade();
    let current_song_label_weak = current_song_label.downgrade();
    stop_button.connect_clicked(move |_| {
        if let (Some(audio_player), Some(label)) =
            (audio_player_weak.upgrade(), current_song_label_weak.upgrade()) {
            audio_player.stop();
            label.set_text("Stopped");
        }
    });

    window.set_child(Some(&main_box));
    window.present();
}

fn show_file_chooser(window: &ApplicationWindow, playlist: &Playlist) {
    let dialog = FileChooserDialog::new(
        Some("Select Audio Files"),
        Some(window),
        gtk::FileChooserAction::Open,
        &[("Cancel", ResponseType::Cancel), ("Open", ResponseType::Accept)],
    );

    dialog.set_select_multiple(true);

    let filter = gtk::FileFilter::new();
    filter.add_mime_type("audio/mpeg");
    filter.add_mime_type("audio/ogg");
    filter.add_pattern("*.mp3");
    filter.add_pattern("*.ogg");
    filter.set_name(Some("Audio Files"));
    dialog.add_filter(&filter);

    let playlist_weak = playlist.downgrade();
    dialog.connect_response(move |dialog, response| {
        if response == ResponseType::Accept {
            if let Some(playlist) = playlist_weak.upgrade() {
                let files = dialog.files();
                for i in 0..files.n_items() {
                    if let Some(file) = files.item(i) {
                        let file = file.downcast::<gio::File>().unwrap();
                        if let Some(path) = file.path() {
                            playlist.add_song(path);
                        }
                    }
                }
            }
        }
        dialog.close();
    });

    dialog.show();
}
