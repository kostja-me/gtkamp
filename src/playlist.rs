use gtk::prelude::*;
use gtk::{glib, ListBox, ScrolledWindow, Label, Widget};
use glib::Object;
use std::path::PathBuf;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct Song {
    pub path: PathBuf,
    pub title: String,
}

impl Song {
    pub fn new(path: PathBuf) -> Self {
        let title = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        Song { path, title }
    }
}

pub struct Playlist {
    songs: Rc<RefCell<Vec<Song>>>,
    current_index: Rc<RefCell<Option<usize>>>,
    list_box: ListBox,
    scrolled_window: ScrolledWindow,
}

impl Playlist {
    pub fn new() -> Self {
        let list_box = ListBox::new();
        list_box.set_selection_mode(gtk::SelectionMode::Single);

        let scrolled_window = ScrolledWindow::new();
        scrolled_window.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        scrolled_window.set_min_content_height(200);
        scrolled_window.set_child(Some(&list_box));

        let songs = Rc::new(RefCell::new(Vec::new()));
        let current_index = Rc::new(RefCell::new(None));

        let playlist = Playlist {
            songs,
            current_index,
            list_box,
            scrolled_window,
        };

        playlist.setup_selection_handling();
        playlist
    }

    fn setup_selection_handling(&self) {
        let current_index = self.current_index.clone();
        self.list_box.connect_row_selected(move |_, row| {
            if let Some(row) = row {
                let index = row.index() as usize;
                *current_index.borrow_mut() = Some(index);
            }
        });
    }

    pub fn add_song(&self, path: PathBuf) {
        let song = Song::new(path.clone());

        let label = Label::new(Some(&song.title));
        label.set_halign(gtk::Align::Start);
        label.set_margin_start(10);
        label.set_margin_end(10);
        label.set_margin_top(5);
        label.set_margin_bottom(5);

        self.list_box.append(&label);
        self.songs.borrow_mut().push(song);

        if self.current_index.borrow().is_none() {
            *self.current_index.borrow_mut() = Some(0);
            if let Some(first_row) = self.list_box.row_at_index(0) {
                self.list_box.select_row(Some(&first_row));
            }
        }
    }

    pub fn get_current_song(&self) -> Option<PathBuf> {
        if let Some(index) = *self.current_index.borrow() {
            self.songs.borrow().get(index).map(|song| song.path.clone())
        } else {
            None
        }
    }

    pub fn get_widget(&self) -> Widget {
        self.scrolled_window.clone().upcast()
    }

    pub fn downgrade(&self) -> PlaylistWeak {
        PlaylistWeak {
            songs: Rc::downgrade(&self.songs),
            current_index: Rc::downgrade(&self.current_index),
            list_box: self.list_box.downgrade(),
            scrolled_window: self.scrolled_window.downgrade(),
        }
    }
}

pub struct PlaylistWeak {
    songs: std::rc::Weak<RefCell<Vec<Song>>>,
    current_index: std::rc::Weak<RefCell<Option<usize>>>,
    list_box: glib::WeakRef<ListBox>,
    scrolled_window: glib::WeakRef<ScrolledWindow>,
}

impl PlaylistWeak {
    pub fn upgrade(&self) -> Option<Playlist> {
        if let (Some(songs), Some(current_index), Some(list_box), Some(scrolled_window)) = (
            self.songs.upgrade(),
            self.current_index.upgrade(),
            self.list_box.upgrade(),
            self.scrolled_window.upgrade(),
        ) {
            Some(Playlist {
                songs,
                current_index,
                list_box,
                scrolled_window,
            })
        } else {
            None
        }
    }
}