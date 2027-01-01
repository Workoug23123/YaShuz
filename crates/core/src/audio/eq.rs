//! Эквалайзер из «Настроек звука»: предусиление и 10 пиковых фильтров ±12 дБ.

use rodio::source::SeekError;
use rodio::Source;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub const FREQS: [f32; 10] = [60.0, 170.0, 310.0, 600.0, 1000.0, 3000.0, 6000.0, 12000.0, 14000.0, 16000.0];

/// Пресеты в порядке выпадающего списка. Первый — «Своя настройка».
pub const PRESETS: [(&str, [f32; 10]); 31] = [
    ("Своя настройка", [0.0; 10]),
    ("По умолчанию", [0.0; 10]),
    ("Классическая музыка", [-0.5, -0.5, -0.5, -0.5, -0.5, -0.5, -3.5, -3.5, -3.5, -4.5]),
    ("Клубная музыка", [-0.5, -0.5, 4.0, 2.5, 2.5, 2.5, 1.5, -0.5, -0.5, -0.5]),
    ("Танцевальная музыка", [4.5, 3.5, 1.0, -0.5, -0.5, -2.5, -3.5, -3.5, -0.5, -0.5]),
    ("Усиление НЧ", [4.0, 4.5, 4.5, 2.5, 0.5, -2.0, -4.0, -5.0, -5.5, -5.5]),
    ("Усиление НЧ и ВЧ", [3.5, 2.5, -0.5, -3.5, -2.0, 0.5, 4.0, 5.5, 6.0, 6.0]),
    ("Усиление ВЧ", [-4.5, -4.5, -4.5, -2.0, 1.0, 5.5, 8.0, 8.0, 8.0, 8.0]),
    ("Колонки ноутбука", [2.0, 5.5, 2.5, -1.5, -1.0, 0.5, 2.0, 4.5, 6.0, 7.0]),
    ("Большой зал", [5.0, 5.0, 2.5, 2.5, -0.5, -2.0, -2.0, -2.0, -0.5, -0.5]),
    ("Концерт", [-2.0, -0.5, 2.0, 2.5, 2.5, 2.5, 2.0, 1.0, 1.0, 1.0]),
    ("Вечеринка", [3.5, 3.5, -0.5, -0.5, -0.5, -0.5, -0.5, -0.5, 3.5, 3.5]),
    ("Поп", [-0.5, 2.0, 3.5, 4.0, 2.5, -0.5, -1.0, -1.0, -0.5, -0.5]),
    ("Регги", [-0.5, -0.5, -0.5, -2.5, -0.5, 3.0, 3.0, -0.5, -0.5, -0.5]),
    ("Рок", [4.0, 2.0, -2.5, -4.0, -1.5, 2.0, 4.0, 5.5, 5.5, 5.5]),
    ("Ска", [-1.0, -2.0, -2.0, -0.5, 2.0, 2.5, 4.0, 4.5, 5.5, 4.5]),
    ("Мягкое звучание", [2.0, 0.5, -0.5, -1.0, -0.5, 2.0, 4.0, 4.5, 5.5, 6.0]),
    ("Софт-рок", [2.0, 2.0, 1.0, -0.5, -2.0, -2.5, -1.5, -0.5, 1.0, 4.0]),
    ("Техно", [4.0, 2.5, -0.5, -2.5, -2.0, -0.5, 4.0, 4.5, 4.5, 4.0]),
    // AutoEq-профили для популярных наушников (под полосы 60 Гц – 16 кГц)
    ("AirPods Pro 2/3 (AutoEq)", [-1.0, -1.5, -0.5, 0.5, 0.0, 1.0, 1.5, 1.0, 0.5, 0.5]),
    ("AirPods Max (AutoEq)", [-1.0, -1.0, 0.0, 1.0, 0.5, 2.0, 1.5, 0.5, 0.0, 0.0]),
    ("AirPods 3/4 (AutoEq)", [2.5, 1.0, -0.5, -0.5, 0.0, 1.5, 1.0, 1.5, 1.0, 0.5]),
    ("Sony WH-1000XM5 (AutoEq)", [-2.5, -3.0, -1.5, 0.5, 1.0, 2.0, 1.0, 0.5, 0.0, 0.0]),
    ("Sennheiser HD 650 (AutoEq)", [3.5, 1.0, -1.0, -0.5, 0.0, -0.5, 1.0, 1.5, 1.0, 0.5]),
    ("Beyerdynamic DT 770 Pro (AutoEq)", [1.5, 0.5, 1.0, 0.5, 0.0, -1.0, -3.5, -2.0, -1.0, 0.0]),
    ("Sony WH-1000XM4 (AutoEq)", [-3.5, -3.0, -1.5, 0.5, 1.5, 2.0, 1.5, 1.0, 0.5, 0.0]),
    ("Audio-Technica ATH-M50x (AutoEq)", [-1.0, -1.5, 0.5, 0.5, 0.0, -1.0, -1.5, -0.5, 0.5, 0.5]),
    ("Marshall Major IV (AutoEq)", [-2.0, -1.5, 0.0, 1.0, 1.5, 2.0, 1.0, 0.5, 0.0, 0.0]),
    ("Samsung Galaxy Buds2 Pro (AutoEq)", [-1.5, -1.0, 0.0, 0.5, 0.0, -0.5, -2.0, -1.0, 0.0, 0.5]),
    ("Harman Target IEM (AutoEq)", [2.0, 0.5, -1.0, -0.5, 0.5, 1.5, 0.5, 0.0, 0.5, 0.5]),
    ("Koss Porta Pro (AutoEq)", [-1.5, -3.0, -2.0, 0.0, 1.0, 2.5, 3.0, 2.0, 1.5, 1.0]),
];

/// Настройки, общие для UI и аудиопотока.
pub struct EqParams {
    on: AtomicBool,
    crossfeed: AtomicBool,
    preamp: AtomicU32,
    gains: [AtomicU32; 10],
    version: AtomicU64,
}

impl Default for EqParams {
    fn default() -> Self {
        EqParams {
            on: AtomicBool::new(false),
            crossfeed: AtomicBool::new(false),
            preamp: AtomicU32::new(1.0f32.to_bits()),
            gains: Default::default(),
            version: AtomicU64::new(1),
        }
    }
}

impl EqParams {
    /// `preamp` — множитель громкости 0,5…1,5, `gains` — дБ по полосам.
    pub fn set(&self, on: bool, preamp: f32, gains: &[f32; 10]) {
        self.on.store(on, Ordering::Relaxed);
        self.preamp.store(preamp.to_bits(), Ordering::Relaxed);
        for (a, g) in self.gains.iter().zip(gains) {
            a.store(g.to_bits(), Ordering::Relaxed);
        }
        self.version.fetch_add(1, Ordering::Release);
    }

    /// Включить или выключить бинауральный Crossfeed (Bauer) для наушников.
    pub fn set_crossfeed(&self, on: bool) {
        self.crossfeed.store(on, Ordering::Relaxed);
        self.version.fetch_add(1, Ordering::Release);
    }
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

impl Biquad {
    /// Пиковый фильтр по RBJ Audio EQ Cookbook (f64, добротность 1,4 — примерно октава).
    /// Расчёт в двойной точности исключает шум квантования на 60 Гц при 96 кГц / 24-bit.
    fn peaking(freq: f32, gain_db: f32, rate: f32) -> Biquad {
        if !rate.is_finite() || rate <= 0.0 || !gain_db.is_finite() || gain_db.abs() < 1e-3 {
            return Biquad { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0 };
        }
        let rate = rate as f64;
        let freq = (freq as f64).min(rate * 0.45);
        let a = 10f64.powf(gain_db as f64 / 40.0);
        let w0 = 2.0 * std::f64::consts::PI * freq / rate;
        let alpha = w0.sin() / (2.0 * 1.4);
        let cos = w0.cos();
        let a0 = 1.0 + alpha / a;
        Biquad {
            b0: (1.0 + alpha * a) / a0,
            b1: -2.0 * cos / a0,
            b2: (1.0 - alpha * a) / a0,
            a1: -2.0 * cos / a0,
            a2: (1.0 - alpha / a) / a0,
        }
    }
}

/// До этого уровня сэмпл не трогаем. Выше мягкая кривая сходится к ±1.
const LIMIT_KNEE: f32 = 0.9;

/// Мягкий порог вместо жёсткого среза. До колена сигнал тот же, дальше производная
/// в колене равна единице и кривая подходит к ±1, без плоской площадки на пике.
fn soft_limit(sample: f32) -> f32 {
    if !sample.is_finite() {
        return 0.0;
    }
    let magnitude = sample.abs();
    if magnitude <= LIMIT_KNEE {
        return sample;
    }
    let rise = (1.0 - LIMIT_KNEE) * ((magnitude - LIMIT_KNEE) / (1.0 - LIMIT_KNEE)).tanh();
    (LIMIT_KNEE + rise).copysign(sample)
}

/// Предусиление меняется, как у оригинала: каждое применение настроек эквалайзера —
/// `preamp.gain.linearRampToValueAtTime(e, currentTime + .3)`. Такая рампа Web Audio идёт не от
/// текущего момента, а от предыдущего события: после паузы в правках громкость почти сразу
/// оказывается у нового значения, а частые правки (ползунок тянут) догоняет с отставанием 0,3 с.
struct Ramp {
    /// Предыдущее событие: кадр и значение. Без кадра — событие было до этого трека, давно.
    from: (Option<u64>, f32),
    /// Запланированные события: кадр, к которому значение должно дойти, и само значение.
    to: VecDeque<(u64, f32)>,
}

impl Ramp {
    fn new(value: f32) -> Ramp {
        Ramp { from: (None, value), to: VecDeque::new() }
    }

    fn at(&mut self, frame: u64) -> f32 {
        while let Some(&(t, v)) = self.to.front() {
            if t > frame {
                break;
            }
            self.from = (Some(t), v);
            self.to.pop_front();
        }
        match (self.from, self.to.front()) {
            (_, None) => self.from.1,
            // Предыдущее событие было давно: значение сразу новое.
            ((None, _), Some(&(_, v1))) => v1,
            ((Some(t0), v0), Some(&(t1, v1))) => {
                if t1 <= t0 {
                    v1
                } else {
                    v0 + (v1 - v0) * (frame.saturating_sub(t0)) as f32 / (t1 - t0) as f32
                }
            }
        }
    }
}

/// Одна полоса: усиление в децибелах едет той же рампой 0,3 с, что и предусиление.
/// Коэффициенты считаются заново от текущего значения рампы, а не подменяются скачком.
struct Band {
    gain: Ramp,
    filter: Biquad,
    built: f32,
}

impl Band {
    fn new() -> Band {
        Band {
            gain: Ramp::new(0.0),
            filter: Biquad { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0 },
            built: 0.0,
        }
    }
}

pub struct Eq<S> {
    inner: S,
    params: Arc<EqParams>,
    version: u64,
    on: bool,
    preamp: Ramp,
    cur_preamp: f32,
    ramps_active: bool,
    /// Битовая маска ненулевых полос (10 бит): в горячем цикле пропускаем плоские полосы.
    active_bands: u16,
    /// Кадров с начала трека: часы для рамп, перемотка их не двигает.
    frame: u64,
    bands: [Band; 10],
    /// Состояние фильтров Transposed Direct Form II в f64: [канал][полоса] = (z1, z2).
    state: Vec<[[f64; 2]; 10]>,
    /// Плавный микс wet/dry при включении/выключении EQ на лету (без щелчка).
    wet: f32,
    /// Мягкий Bauer crossfeed для наушников (700 Гц ФНЧ, -4.5 дБ перекрёстное подмешивание).
    crossfeed: bool,
    cf_wet: f64,
    cf_alpha: f64,
    cf_lp: [f64; 2],
    cf_pending_r: Option<f32>,
    ch: usize,
    count: u32,
}

const BYPASS_STEP: f32 = 1.0 / 256.0;

impl<S: Source<Item = f32>> Eq<S> {
    pub fn new(inner: S, params: Arc<EqParams>) -> Self {
        let mut eq = Eq {
            inner,
            params,
            version: 0,
            on: false,
            preamp: Ramp::new(1.0),
            cur_preamp: 1.0,
            ramps_active: false,
            active_bands: 0,
            frame: 0,
            bands: std::array::from_fn(|_| Band::new()),
            state: Vec::new(),
            wet: 0.0,
            crossfeed: false,
            cf_wet: 0.0,
            cf_alpha: 0.0,
            cf_lp: [0.0; 2],
            cf_pending_r: None,
            ch: 0,
            count: 0,
        };
        eq.version = eq.params.version.load(Ordering::Acquire);
        eq.on = eq.params.on.load(Ordering::Relaxed);
        eq.crossfeed = eq.params.crossfeed.load(Ordering::Relaxed);
        eq.cf_wet = if eq.crossfeed { 1.0 } else { 0.0 };
        eq.cf_alpha = 1.0 - (-2.0 * std::f64::consts::PI * 700.0 / eq.rate() as f64).exp();
        eq.wet = if eq.on { 1.0 } else { 0.0 };
        let channels = eq.inner.channels().max(1) as usize;
        eq.state = vec![[[0.0; 2]; 10]; channels];
        // Новый трек начинает с уже установленного значения, без рампы.
        let preamp_val = f32::from_bits(eq.params.preamp.load(Ordering::Relaxed));
        eq.preamp = Ramp::new(preamp_val);
        eq.cur_preamp = preamp_val;
        eq.snap_bands();
        eq
    }

    fn rate(&self) -> f32 {
        self.inner.sample_rate().max(8000) as f32
    }

    fn refresh(&mut self) {
        let v = self.params.version.load(Ordering::Acquire);
        if v == self.version {
            return;
        }
        self.version = v;
        let was_on = self.on;
        self.on = self.params.on.load(Ordering::Relaxed);
        let new_cf = self.params.crossfeed.load(Ordering::Relaxed);
        if new_cf != self.crossfeed {
            if new_cf && self.cf_wet <= 0.0 {
                self.cf_lp = [0.0; 2];
            }
            self.crossfeed = new_cf;
        }
        let rate = self.rate();
        if self.on && !was_on && self.wet <= 0.0 {
            self.state.fill([[0.0; 2]; 10]);
        }
        // Оригинал применяет настройки, только пока эквалайзер включён.
        if self.on {
            let at = self.frame + ((0.3 * rate) as u64).max(1);
            let push_target = |q: &mut VecDeque<(u64, f32)>, v: f32| {
                while q.back().is_some_and(|&(t, _)| t >= at) {
                    q.pop_back();
                }
                q.push_back((at, v));
            };
            let preamp = f32::from_bits(self.params.preamp.load(Ordering::Relaxed));
            push_target(&mut self.preamp.to, preamp);
            for (i, band) in self.bands.iter_mut().enumerate() {
                let gain = f32::from_bits(self.params.gains[i].load(Ordering::Relaxed));
                push_target(&mut band.gain.to, gain);
            }
            self.ramps_active = true;
        }
        let channels = self.inner.channels().max(1) as usize;
        if self.state.len() != channels {
            self.state = vec![[[0.0; 2]; 10]; channels];
        }
    }

    /// Поставить полосы на текущие децибелы. Якорь рампы — этот кадр, поэтому
    /// следующая правка ползунка едет 0,3 с, а не начинается «давним» скачком.
    fn snap_bands(&mut self) {
        let rate = self.rate();
        self.active_bands = 0;
        for (i, band) in self.bands.iter_mut().enumerate() {
            let gain = f32::from_bits(self.params.gains[i].load(Ordering::Relaxed));
            band.gain = Ramp { from: (Some(self.frame), gain), to: VecDeque::new() };
            band.filter = Biquad::peaking(FREQS[i], gain, rate);
            band.built = gain;
            if gain.abs() >= 1e-3 {
                self.active_bands |= 1u16 << i;
            }
        }
    }

    fn update_bands(&mut self) {
        let rate = self.rate();
        for (i, band) in self.bands.iter_mut().enumerate() {
            let gain = band.gain.at(self.frame);
            if (gain - band.built).abs() < 1e-3 {
                continue;
            }
            band.filter = Biquad::peaking(FREQS[i], gain, rate);
            band.built = gain;
            if gain.abs() >= 1e-3 {
                self.active_bands |= 1u16 << i;
            } else {
                self.active_bands &= !(1u16 << i);
            }
        }
    }
}

impl<S: Source<Item = f32>> Eq<S> {
    fn process_eq(&mut self, x: f32) -> f32 {
        self.count += 1;
        if self.count >= 2048 && self.ch == 0 {
            self.count = 0;
            self.refresh();
        }
        let channels = self.state.len().max(1);
        let ch = self.ch % channels;
        self.ch = (self.ch + 1) % channels;
        if ch == 0 {
            self.frame += 1;
        }
        if ch == 0 {
            if self.on && self.wet < 1.0 {
                self.wet = (self.wet + BYPASS_STEP).min(1.0);
            } else if !self.on && self.wet > 0.0 {
                self.wet = (self.wet - BYPASS_STEP).max(0.0);
            }
        }
        if !self.on && self.wet <= 0.0 {
            return x;
        }
        if ch == 0 && self.ramps_active {
            self.cur_preamp = self.preamp.at(self.frame);
            self.update_bands();
            if self.preamp.to.is_empty() && self.bands.iter().all(|b| b.gain.to.is_empty()) {
                self.ramps_active = false;
            }
        }
        let mut y = (x * self.cur_preamp) as f64;
        if self.active_bands != 0 {
            let st = &mut self.state[ch];
            let mut mask = self.active_bands;
            while mask != 0 {
                let i = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let f = self.bands[i].filter;
                let s = &mut st[i];
                let out = f.b0 * y + s[0];
                let mut z1 = f.b1 * y - f.a1 * out + s[1];
                let mut z2 = f.b2 * y - f.a2 * out;
                if z1.abs() < 1e-24 { z1 = 0.0; }
                if z2.abs() < 1e-24 { z2 = 0.0; }
                s[0] = z1;
                s[1] = z2;
                y = out;
            }
        }
        let wet_out = soft_limit(y as f32);
        if self.wet >= 1.0 {
            wet_out
        } else {
            x + (wet_out - x) * self.wet
        }
    }
}

impl<S: Source<Item = f32>> Iterator for Eq<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if let Some(r) = self.cf_pending_r.take() {
            return Some(r);
        }
        let x = self.inner.next()?;
        let out_l = self.process_eq(x);
        if (self.crossfeed || self.cf_wet > 0.0) && self.state.len() == 2 && self.ch == 1 {
            if let Some(xr) = self.inner.next() {
                let out_r = self.process_eq(xr);
                if self.crossfeed && self.cf_wet < 1.0 {
                    self.cf_wet = (self.cf_wet + BYPASS_STEP as f64).min(1.0);
                } else if !self.crossfeed && self.cf_wet > 0.0 {
                    self.cf_wet = (self.cf_wet - BYPASS_STEP as f64).max(0.0);
                }
                // Bauer crossfeed: 700 Hz 1-pole LP cross-bleed at ~-4.5 dB, плавный микс без щелчка
                let a = self.cf_alpha;
                let ol = if out_l.is_finite() { out_l as f64 } else { 0.0 };
                let or = if out_r.is_finite() { out_r as f64 } else { 0.0 };
                self.cf_lp[0] += a * (ol - self.cf_lp[0]);
                self.cf_lp[1] += a * (or - self.cf_lp[1]);
                if self.cf_lp[0].abs() < 1e-24 { self.cf_lp[0] = 0.0; }
                if self.cf_lp[1].abs() < 1e-24 { self.cf_lp[1] = 0.0; }
                const DIRECT: f64 = 0.78;
                const CROSS: f64 = 0.22;
                let wet_l = ol * DIRECT + self.cf_lp[1] * CROSS;
                let wet_r = or * DIRECT + self.cf_lp[0] * CROSS;
                let l = (ol + (wet_l - ol) * self.cf_wet) as f32;
                let r = (or + (wet_r - or) * self.cf_wet) as f32;
                self.cf_pending_r = Some(r);
                return Some(l);
            }
        }
        Some(out_l)
    }
}

impl<S: Source<Item = f32>> Source for Eq<S> {
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }

    fn channels(&self) -> u16 {
        self.inner.channels()
    }

    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.state.fill([[0.0; 2]; 10]);
        self.cf_lp = [0.0; 2];
        self.cf_pending_r = None;
        self.ch = 0;
        self.inner.try_seek(pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Те же правки, что в OfflineAudioContext Chromium с `linearRampToValueAtTime(v, currentTime + .3)`
    /// (кадр — миллисекунда); ожидаемые значения сняты с него.
    #[test]
    fn preamp_ramp_matches_web_audio() {
        let mut r = Ramp { from: (Some(300), 0.5), to: VecDeque::new() };
        let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
        // Правка через 0,7 с после конца прошлой рампы: сразу 70% пути.
        r.to.push_back((1300, 1.5));
        for (t, v) in [(1000, 1.2), (1100, 1.3), (1300, 1.5), (1990, 1.5)] {
            assert!(close(r.at(t), v), "{t}");
        }
        r.to.push_back((2300, 1.0));
        for (t, v) in [(2000, 1.15), (2150, 1.075), (2300, 1.0)] {
            assert!(close(r.at(t), v), "{t}");
        }
        // Ползунок тянут: правка каждые 20 мс, значение идёт за ними с отставанием 0,3 с.
        for k in 0..10u64 {
            r.to.push_back((3300 + 20 * k, 0.5 + 0.05 * k as f32));
            if k == 0 {
                assert!(close(r.at(3000), 0.65));
            }
        }
        for (t, v) in [(3100, 0.6), (3200, 0.55), (3300, 0.5), (3400, 0.75), (3500, 0.95)] {
            assert!(close(r.at(t), v), "{t}");
        }
        assert!(r.to.is_empty());
    }

    #[test]
    fn new_track_starts_at_current_preamp() {
        let params = Arc::new(EqParams::default());
        params.set(true, 0.5, &[0.0; 10]);
        let src = rodio::source::SineWave::new(440.0).take_duration(Duration::from_millis(50));
        let mut eq = Eq::new(src, params);
        assert_eq!(eq.preamp.at(eq.frame), 0.5);
        assert!(eq.preamp.to.is_empty());
        let _ = eq.next();
    }

    #[test]
    fn soft_limit_leaves_the_knee_and_rounds_what_would_have_been_cut() {
        assert_eq!(soft_limit(0.25), 0.25);
        assert_eq!(soft_limit(-0.9), -0.9);
        let rounded = soft_limit(1.2);
        assert!(rounded > LIMIT_KNEE && rounded < 1.0, "{rounded}");
        assert!(soft_limit(-1.2) > -1.0 && soft_limit(-1.2) < -LIMIT_KNEE);
        assert!(soft_limit(6.0) <= 1.0);
        assert!(soft_limit(-6.0) >= -1.0);
    }

    #[test]
    fn disabled_eq_does_not_limit() {
        let params = Arc::new(EqParams::default());
        params.set(false, 1.5, &[12.0; 10]);
        let src = rodio::buffer::SamplesBuffer::new(1, 44_100, vec![1.2, -1.2]);
        let mut eq = Eq::new(src, params);
        assert_eq!(eq.next(), Some(1.2));
        assert_eq!(eq.next(), Some(-1.2));
    }

    #[test]
    fn enabled_eq_rounds_a_peak_instead_of_flattening_it() {
        let params = Arc::new(EqParams::default());
        params.set(true, 1.5, &[0.0; 10]);
        let rate = 44_100u32;
        let samples: Vec<f32> = (0..rate).map(|n| (std::f32::consts::TAU * 440.0 * n as f32 / rate as f32).sin()).collect();
        let src = rodio::buffer::SamplesBuffer::new(1, rate, samples);
        let played: Vec<f32> = Eq::new(src, params).take(rate as usize).collect();
        let peak = played.iter().fold(0.0f32, |peak, sample| peak.max(sample.abs()));
        // Жёсткий срез дал бы ровно 1. Мягкий порог остаётся ниже полной шкалы.
        assert!(peak > 0.99 && peak < 1.0, "{peak}");
    }

    #[test]
    fn band_gain_follows_the_preamp_ramp() {
        let params = Arc::new(EqParams::default());
        params.set(true, 1.0, &[0.0; 10]);
        let rate = 44_100u32;
        let samples: Vec<f32> = (0..rate * 2)
            .map(|n| 0.05 * (std::f32::consts::TAU * 1000.0 * n as f32 / rate as f32).sin())
            .collect();
        let mut eq = Eq::new(rodio::buffer::SamplesBuffer::new(1, rate, samples), params.clone());
        for _ in 0..rate / 10 {
            eq.next();
        }
        let quiet = peak_of(&mut eq, 200);
        let mut gains = [0.0; 10];
        gains[4] = 12.0;
        params.set(true, 1.0, &gains);
        // Настройки подхватываются раз в 2048 сэмплов, затем полоса только начинает рампу.
        for _ in 0..2048 {
            eq.next();
        }
        let early = peak_of(&mut eq, 100);
        for _ in 0..rate * 4 / 10 {
            eq.next();
        }
        let late = peak_of(&mut eq, 200);
        assert!(early < quiet * 1.8, "рано {early}, было {quiet}");
        assert!(late > quiet * 3.0, "после рампы {late}, было {quiet}");
    }

    fn peak_of(eq: &mut impl Iterator<Item = f32>, n: usize) -> f32 {
        (0..n).filter_map(|_| eq.next()).fold(0.0, |peak, sample| peak.max(sample.abs()))
    }
}
