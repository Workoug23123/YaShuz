//! Медиаклавиши и «Сейчас играет» (Control Center / экран блокировки) на macOS через souvlaki.

use std::time::{Duration, Instant};
use souvlaki::{
    MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig,
    SeekDirection,
};
use yamusic_core::config::log;
use yamusic_core::player::Player;

pub enum Event {
    PlayPause,
    Play,
    Pause,
    Next,
    Prev,
    Seek(f32),
    SeekBy(f32),
    Shuffle(bool),
}

pub fn spawn(player: Player, on_event: impl Fn(Event) + Send + 'static) {
    let started = std::thread::Builder::new().name("now-playing".into()).spawn(move || {
        let config = PlatformConfig {
            dbus_name: "yashuz",
            display_name: env!("APP_NAME"),
            hwnd: None,
        };
        let mut controls = match MediaControls::new(config) {
            Ok(c) => c,
            Err(e) => {
                log(format!("Now Playing: не удалось инициализировать: {e}"));
                return;
            }
        };
        if let Err(e) = controls.attach(move |ev| {
            let mapped = match ev {
                MediaControlEvent::Play => Some(Event::Play),
                MediaControlEvent::Pause | MediaControlEvent::Stop => Some(Event::Pause),
                MediaControlEvent::Toggle => Some(Event::PlayPause),
                MediaControlEvent::Next => Some(Event::Next),
                MediaControlEvent::Previous => Some(Event::Prev),
                MediaControlEvent::SetPosition(MediaPosition(d)) => Some(Event::Seek(d.as_secs_f32())),
                MediaControlEvent::SeekBy(dir, d) => {
                    let secs = d.as_secs_f32();
                    Some(Event::SeekBy(match dir {
                        SeekDirection::Forward => secs,
                        SeekDirection::Backward => -secs,
                    }))
                }
                MediaControlEvent::SetShuffle(on) => Some(Event::Shuffle(on)),
                _ => None,
            };
            if let Some(e) = mapped {
                on_event(e);
            }
        }) {
            log(format!("Now Playing: не удалось подключить обработчик: {e}"));
            return;
        }

        let mut last_track: Option<String> = None;
        let mut last_playing: Option<bool> = None;
        let mut last_shuffle: Option<bool> = None;
        let mut last_pos_sync: Option<(Instant, f32)> = None;

        loop {
            std::thread::sleep(Duration::from_millis(if last_playing == Some(true) { 500 } else { 400 }));
            let s = player.state();
            let id = s.track.as_ref().map(|t| t.id.clone());

            if id != last_track {
                last_track = id.clone();
                if let Some(t) = s.track.as_ref() {
                    let title = if t.version.is_empty() { t.title.clone() } else { format!("{} ({})", t.title, t.version) };
                    let cover = t.cover_url(400);
                    let dur = (t.duration_ms > 0).then(|| Duration::from_millis(t.duration_ms));
                    let _ = controls.set_metadata(MediaMetadata {
                        title: Some(title.as_str()),
                        artist: (!t.artists.is_empty()).then_some(t.artists.as_str()),
                        album: (!t.album_title.is_empty()).then_some(t.album_title.as_str()),
                        cover_url: cover.as_deref(),
                        duration: dur,
                    });
                } else {
                    let _ = controls.set_metadata(MediaMetadata::default());
                }
                last_playing = None;
                last_pos_sync = None;
            }

            if last_shuffle != Some(s.shuffle) {
                last_shuffle = Some(s.shuffle);
                let _ = controls.set_shuffle(Some(s.shuffle));
            }

            let jumped = last_pos_sync.is_none_or(|(at, prev)| {
                let elapsed = at.elapsed().as_secs_f32();
                let expected = if s.playing { prev + elapsed } else { prev };
                (s.position - expected).abs() > 1.5 || (s.playing && (s.speed - 1.0).abs() > 0.05 && elapsed >= 2.0)
            });

            if last_playing != Some(s.playing) || jumped {
                last_playing = Some(s.playing);
                last_pos_sync = Some((Instant::now(), s.position));
                let safe_pos = if s.position.is_finite() && s.position > 0.0 { s.position } else { 0.0 };
                let pos = Some(MediaPosition(Duration::from_secs_f32(safe_pos)));
                let playback = if s.track.is_none() {
                    MediaPlayback::Stopped
                } else if s.playing {
                    MediaPlayback::Playing { progress: pos }
                } else {
                    MediaPlayback::Paused { progress: pos }
                };
                let _ = controls.set_playback(playback);
            }
        }
    });
    if let Err(e) = started {
        log(format!("Now Playing: поток не запустился: {e}"));
    }
}
