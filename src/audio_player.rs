use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::cell::RefCell;
use std::rc::Rc;

pub struct AudioPlayer {
    sink: Rc<RefCell<Option<Sink>>>,
    _stream: OutputStream,
    stream_handle: OutputStreamHandle,
}

impl AudioPlayer {
    pub fn new() -> Self {
        let (_stream, stream_handle) = OutputStream::try_default()
            .expect("Failed to initialize audio output stream");

        AudioPlayer {
            sink: Rc::new(RefCell::new(None)),
            _stream,
            stream_handle,
        }
    }

    pub fn play(&self, file_path: &PathBuf) {
        self.stop();

        match self.load_audio_file(file_path) {
            Ok(source) => {
                let sink = Sink::try_new(&self.stream_handle)
                    .expect("Failed to create audio sink");

                sink.append(source);
                sink.play();

                *self.sink.borrow_mut() = Some(sink);
            }
            Err(e) => {
                eprintln!("Failed to load audio file {:?}: {}", file_path, e);
            }
        }
    }

    pub fn pause(&self) {
        if let Some(sink) = self.sink.borrow().as_ref() {
            sink.pause();
        }
    }

    pub fn resume(&self) {
        if let Some(sink) = self.sink.borrow().as_ref() {
            sink.play();
        }
    }

    pub fn stop(&self) {
        if let Some(sink) = self.sink.borrow_mut().take() {
            sink.stop();
        }
    }

    pub fn is_paused(&self) -> bool {
        if let Some(sink) = self.sink.borrow().as_ref() {
            sink.is_paused()
        } else {
            false
        }
    }

    pub fn is_empty(&self) -> bool {
        if let Some(sink) = self.sink.borrow().as_ref() {
            sink.empty()
        } else {
            true
        }
    }

    fn load_audio_file(&self, file_path: &PathBuf) -> Result<Decoder<BufReader<File>>, Box<dyn std::error::Error>> {
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        let source = Decoder::new(reader)?;
        Ok(source)
    }

    pub fn downgrade(&self) -> AudioPlayerWeak {
        AudioPlayerWeak {
            sink: Rc::downgrade(&self.sink),
        }
    }
}

pub struct AudioPlayerWeak {
    sink: std::rc::Weak<RefCell<Option<Sink>>>,
}

impl AudioPlayerWeak {
    pub fn upgrade(&self) -> Option<AudioPlayerRef> {
        if let Some(sink) = self.sink.upgrade() {
            Some(AudioPlayerRef { sink })
        } else {
            None
        }
    }
}

pub struct AudioPlayerRef {
    sink: Rc<RefCell<Option<Sink>>>,
}

impl AudioPlayerRef {
    pub fn play(&self, file_path: &PathBuf) {
        self.stop();

        match self.load_audio_file(file_path) {
            Ok(source) => {
                let (_stream, stream_handle) = OutputStream::try_default()
                    .expect("Failed to initialize audio output stream");

                let sink = Sink::try_new(&stream_handle)
                    .expect("Failed to create audio sink");

                sink.append(source);
                sink.play();

                *self.sink.borrow_mut() = Some(sink);
            }
            Err(e) => {
                eprintln!("Failed to load audio file {:?}: {}", file_path, e);
            }
        }
    }

    pub fn pause(&self) {
        if let Some(sink) = self.sink.borrow().as_ref() {
            sink.pause();
        }
    }

    pub fn stop(&self) {
        if let Some(sink) = self.sink.borrow_mut().take() {
            sink.stop();
        }
    }

    fn load_audio_file(&self, file_path: &PathBuf) -> Result<Decoder<BufReader<File>>, Box<dyn std::error::Error>> {
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        let source = Decoder::new(reader)?;
        Ok(source)
    }
}