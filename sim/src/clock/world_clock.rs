use super::tick::{simulation_tick,_ticks_per_second};

const _day_ticks:u64=24*60*_ticks_per_second;
const _night_ticks:u64=24*60*_ticks_per_second;
const _cycle_ticks:u64=_day_ticks+_night_ticks;
const _game_day_seconds:u64=24*60*60;
const _start_hour:u64=6;

#[derive(Clone,Debug,Default)]
pub struct world_clock{
    _tick:u64,
}

impl world_clock{
    pub fn advance(&mut self)->simulation_tick{
        self._tick=self._tick.saturating_add(1);
        simulation_tick{_index:self._tick}
    }

    pub fn set_tick(&mut self,_tick:u64)->simulation_tick{
        self._tick=_tick;
        simulation_tick{_index:self._tick}
    }

    pub fn tick_index(&self)->u64{
        self._tick
    }

    pub fn day(&self)->u64{
        self._tick/_cycle_ticks
    }

    pub fn cycle_tick(&self)->u64{
        self._tick%_cycle_ticks
    }

    pub fn cycle_ticks(&self)->u64{
        _cycle_ticks
    }

    pub fn day_ticks(&self)->u64{
        _day_ticks
    }

    pub fn night_ticks(&self)->u64{
        _night_ticks
    }

    pub fn time_of_day(&self)->(u32,u32){
        let _game_seconds=(
            _start_hour*3600
            +self.cycle_tick()*_game_day_seconds/_cycle_ticks
        )%_game_day_seconds;

        (
            (_game_seconds/3600) as u32,
            ((_game_seconds/60)%60) as u32,
        )
    }

    pub fn sun_direction(&self)->[f32;3]{
        let _phase=self.cycle_tick() as f64/_cycle_ticks as f64;
        let _angle=_phase*std::f64::consts::TAU;

        [
            _angle.cos() as f32,
            _angle.sin() as f32,
            0.0,
        ]
    }

    pub fn sun_elevation(&self,_surface_normal:[f32;3])->f32{
        let _direction=self.sun_direction();

        let _length=(
            _surface_normal[0]*_surface_normal[0]
            +_surface_normal[1]*_surface_normal[1]
            +_surface_normal[2]*_surface_normal[2]
        ).sqrt();

        if _length<0.0001{
            return 0.0;
        }

        (
            _surface_normal[0]/_length*_direction[0]
            +_surface_normal[1]/_length*_direction[1]
            +_surface_normal[2]/_length*_direction[2]
        ).clamp(-1.0,1.0)
    }

    pub fn daylight(&self)->f32{
        let _phase=self.cycle_tick() as f64/_cycle_ticks as f64;
        let _angle=_phase*std::f64::consts::TAU;

        (_angle.sin() as f32).max(0.0).powf(0.65)
    }

    pub fn star_visibility(&self)->f32{
        1.0-self.daylight()
    }

    pub fn is_day(&self)->bool{
        self.daylight()>0.01
    }
}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn cycle_has_172800_ticks(){
        let _clock=world_clock::default();
        assert_eq!(_clock.cycle_ticks(),172800);
    }

    #[test]
    fn day_and_night_have_equal_duration(){
        let _clock=world_clock::default();
        assert_eq!(_clock.day_ticks(),86400);
        assert_eq!(_clock.night_ticks(),86400);
    }

    #[test]
    fn time_starts_at_six(){
        let _clock=world_clock::default();
        assert_eq!(_clock.time_of_day(),(6,0));
    }

    #[test]
    fn time_is_twelve_after_quarter_cycle(){
        let mut _clock=world_clock::default();
        _clock.set_tick(43200);
        assert_eq!(_clock.time_of_day(),(12,0));
    }

    #[test]
    fn day_changes_after_full_cycle(){
        let mut _clock=world_clock::default();
        _clock.set_tick(172800);
        assert_eq!(_clock.day(),1);
        assert_eq!(_clock.time_of_day(),(6,0));
    }
}