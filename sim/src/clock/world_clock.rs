use super::tick::{_ticks_per_second, simulation_tick};

const _day_ticks: u64 = 3 * 60 * 60 * _ticks_per_second;
const _night_ticks: u64 = 3 * 60 * 60 * _ticks_per_second;
const _cycle_ticks: u64 = _day_ticks + _night_ticks;
const _game_day_seconds: u64 = 24 * 60 * 60;
const _start_hour: u64 = 6;

#[derive(Clone, Debug, Default)]
pub struct world_clock {
    _tick: u64,
}

impl world_clock {
    pub fn advance(&mut self) -> simulation_tick {
        self._tick = self._tick.saturating_add(1);
        simulation_tick { _index: self._tick }
    }

    pub fn set_tick(&mut self, _tick: u64) -> simulation_tick {
        self._tick = _tick;
        simulation_tick { _index: self._tick }
    }

    pub fn set_time_of_day(&mut self, _hour: u32, _minute: u32) -> simulation_tick {
        let _seconds = (_hour as u64 % 24) * 3600 + (_minute as u64 % 60) * 60;

        let _shifted = (_seconds + _game_day_seconds - _start_hour * 3600) % _game_day_seconds;

        let _cycle_tick = _shifted * _cycle_ticks / _game_day_seconds;
        let _day_start = self.day() * _cycle_ticks;

        self.set_tick(_day_start + _cycle_tick)
    }

    pub fn preset_time(&self, _name: &str) -> Option<(u32, u32)> {
        let _text = _name.trim().to_lowercase();

        if let Some((_hour_text, _minute_text)) = _text.split_once(':') {
            let _hour = _hour_text.trim().parse::<u32>().ok()?;
            let _minute = _minute_text.trim().parse::<u32>().ok()?;

            if _hour < 24 && _minute < 60 {
                return Some((_hour, _minute));
            }

            return None;
        }

        match _text.as_str() {
            "dawn" | "sunrise" => Some((6, 0)),
            "morning" => Some((8, 0)),
            "day" | "noon" => Some((12, 0)),
            "evening" => Some((17, 0)),
            "sunset" | "dusk" => Some((18, 0)),
            "night" => Some((22, 0)),
            "midnight" => Some((0, 0)),
            "predawn" => Some((4, 0)),
            _ => None,
        }
    }

    pub fn tick_index(&self) -> u64 {
        self._tick
    }

    pub fn day(&self) -> u64 {
        self._tick / _cycle_ticks
    }

    pub fn cycle_tick(&self) -> u64 {
        self._tick % _cycle_ticks
    }

    pub fn cycle_ticks(&self) -> u64 {
        _cycle_ticks
    }

    pub fn day_ticks(&self) -> u64 {
        _day_ticks
    }

    pub fn night_ticks(&self) -> u64 {
        _night_ticks
    }

    pub fn time_of_day(&self) -> (u32, u32) {
        let _game_seconds = (_start_hour * 3600
            + self.cycle_tick() * _game_day_seconds / _cycle_ticks)
            % _game_day_seconds;

        (
            (_game_seconds / 3600) as u32,
            ((_game_seconds / 60) % 60) as u32,
        )
    }

    pub fn sun_direction(&self) -> [f32; 3] {
        let _phase = self.cycle_tick() as f64 / _cycle_ticks as f64;
        let _angle = _phase * std::f64::consts::TAU;

        [_angle.cos() as f32, _angle.sin() as f32, 0.0]
    }

    pub fn moon_direction(&self) -> [f32; 3] {
        let _sun = self.sun_direction();

        [-_sun[0], -_sun[1], -_sun[2]]
    }

    pub fn sun_elevation(&self, _surface_normal: [f32; 3]) -> f32 {
        let _direction = self.sun_direction();

        let _length = (_surface_normal[0] * _surface_normal[0]
            + _surface_normal[1] * _surface_normal[1]
            + _surface_normal[2] * _surface_normal[2])
            .sqrt();

        if _length < 0.0001 {
            return 0.0;
        }

        (_surface_normal[0] / _length * _direction[0]
            + _surface_normal[1] / _length * _direction[1]
            + _surface_normal[2] / _length * _direction[2])
            .clamp(-1.0, 1.0)
    }

    pub fn daylight(&self) -> f32 {
        let _phase = self.cycle_tick() as f64 / _cycle_ticks as f64;
        let _angle = _phase * std::f64::consts::TAU;

        (_angle.sin() as f32).max(0.0).powf(0.65)
    }

    pub fn star_visibility(&self) -> f32 {
        1.0 - self.daylight()
    }

    pub fn is_day(&self) -> bool {
        self.daylight() > 0.01
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_has_1296000_ticks() {
        let _clock = world_clock::default();
        assert_eq!(_clock.cycle_ticks(), 1296000);
    }

    #[test]
    fn day_and_night_have_equal_duration() {
        let _clock = world_clock::default();
        assert_eq!(_clock.day_ticks(), 648000);
        assert_eq!(_clock.night_ticks(), 648000);
    }

    #[test]
    fn time_starts_at_six() {
        let _clock = world_clock::default();
        assert_eq!(_clock.time_of_day(), (6, 0));
    }

    #[test]
    fn time_is_twelve_after_quarter_cycle() {
        let mut _clock = world_clock::default();
        _clock.set_tick(324000);
        assert_eq!(_clock.time_of_day(), (12, 0));
    }

    #[test]
    fn day_changes_after_full_cycle() {
        let mut _clock = world_clock::default();
        _clock.set_tick(1296000);
        assert_eq!(_clock.day(), 1);
        assert_eq!(_clock.time_of_day(), (6, 0));
    }

    #[test]
    fn set_time_of_day_matches_time_of_day() {
        let mut _clock = world_clock::default();
        _clock.set_time_of_day(0, 0);
        assert_eq!(_clock.cycle_tick(), 972000);
        assert_eq!(_clock.time_of_day(), (0, 0));
        _clock.set_time_of_day(14, 30);
        assert_eq!(_clock.time_of_day(), (14, 30));
    }

    #[test]
    fn set_time_of_day_keeps_day() {
        let mut _clock = world_clock::default();
        _clock.set_tick(1296000 * 3 + 10);
        _clock.set_time_of_day(12, 0);
        assert_eq!(_clock.day(), 3);
        assert_eq!(_clock.time_of_day(), (12, 0));
    }

    #[test]
    fn presets_are_parsed() {
        let _clock = world_clock::default();
        assert_eq!(_clock.preset_time("night"), Some((22, 0)));
        assert_eq!(_clock.preset_time("Evening"), Some((17, 0)));
        assert_eq!(_clock.preset_time("07:45"), Some((7, 45)));
        assert_eq!(_clock.preset_time("25:00"), None);
        assert_eq!(_clock.preset_time("abc"), None);
    }
}
