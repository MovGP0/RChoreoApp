use super::super::types::AudioPlayer;
use super::super::types::AudioPlayerSample;
use web_sys::HtmlAudioElement;

pub(super) struct BrowserAudioPlayerActor {
    audio: HtmlAudioElement,
    balance: f64,
}

impl BrowserAudioPlayerActor {
    pub(super) fn new(file_path: String) -> Self {
        let audio = HtmlAudioElement::new_with_src(&file_path).expect("audio element");
        audio.set_preload("metadata");
        Self {
            audio,
            balance: 0.0,
        }
    }
}

impl Drop for BrowserAudioPlayerActor {
    fn drop(&mut self) {
        let _ = self.audio.pause();
        let _ = self.audio.remove_attribute("src");
        self.audio.load();
    }
}

impl AudioPlayer for BrowserAudioPlayerActor {
    fn sample(&self) -> AudioPlayerSample {
        let duration = self.audio.duration();
        AudioPlayerSample {
            is_playing: !self.audio.paused() && !self.audio.ended(),
            can_seek: duration.is_finite() && duration > 0.0,
            can_set_speed: true,
            duration: if duration.is_finite() { duration } else { 0.0 },
            position: self.audio.current_time(),
            speed: self.audio.playback_rate(),
            volume: self.audio.volume(),
            balance: self.balance,
            loop_enabled: self.audio.loop_(),
        }
    }

    fn play(&mut self) {
        if let Ok(promise) = self.audio.play() {
            wasm_bindgen_futures::spawn_local(async move {
                if let Err(error) = wasm_bindgen_futures::JsFuture::from(promise).await {
                    log::warn!("Browser could not start audio: {error:?}");
                }
            });
        }
    }

    fn pause(&mut self) {
        let _ = self.audio.pause();
    }

    fn stop(&mut self) {
        self.pause();
        self.seek(0.);
    }

    fn seek(&mut self, position: f64) {
        if position.is_finite() {
            self.audio.set_current_time(position.max(0.));
        }
    }

    fn set_speed(&mut self, speed: f64) {
        self.audio.set_playback_rate(speed.clamp(0.25, 4.0));
    }

    fn set_volume(&mut self, volume: f64) {
        self.audio.set_volume(volume.clamp(0.0, 1.0));
    }

    fn set_balance(&mut self, balance: f64) {
        self.balance = balance.clamp(-1., 1.);
    }

    fn set_loop(&mut self, loop_enabled: bool) {
        self.audio.set_loop(loop_enabled);
    }
}
