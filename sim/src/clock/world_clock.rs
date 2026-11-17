
use super::tick::{simulation_tick,_ticks_per_second};

const _day_ticks:u64=24*60*_ticks_per_second;
const _night_ticks:u64=24*60*_ticks_per_second;
const _cycle_ticks:u64=_day_ticks+_night_ticks;

#[derive(Clone,Debug)]
pub struct world_clock{
    _tick:u64,
    _day:u64,
    _cycle_tick:u64,
    _time_of_day_seconds:f64,
    _daylight:f32,
    _star_visibility:f32,
    _sun_direction:[f32;3],
    _is_day:bool,
}

impl Default for world_clock{
    fn default()->Self{
        Self{
            _tick:0,
            _day:0,
            _cycle_tick:0,
            _time_of_day_seconds:6.0*3600.0,
            _daylight:0.0,
            _star_visibility:1.0,
            _sun_direction:[1.0,0.0,0.0],
            _is_day:false,
        }
    }
}

impl world_clock{
    pub fn advance(&mut self)->simulation_tick{
        self._tick+=1;
        self._cycle_tick=(self._cycle_tick+1)%_cycle_ticks;

        if self._cycle_tick==0{
            self._day+=1;
        }

        let _phase=self._cycle_tick as f64/_cycle_ticks as f64;
        let _angle=(_phase*std::f64::consts::TAU) as f32;

        self._time_of_day_seconds=((6.0+_phase*24.0)%24.0)*3600.0;
        self._daylight=_angle.sin().max(0.0).powf(0.65);
        self._star_visibility=1.0-self._daylight;
        self._sun_direction=[_angle.cos(),_angle.sin(),0.0];
        self._is_day=self._daylight>0.01;

        simulation_tick{
            _index:self._tick,
        }
    }

    pub fn set_time_of_day_seconds(&mut self,_seconds:f64){
        let _seconds=_seconds.rem_euclid(86400.0);
        let _hours=_seconds/3600.0;
        let _phase=(_hours-6.0).rem_euclid(24.0)/24.0;

        self._cycle_tick=(_phase*_cycle_ticks as f64).round() as u64%_cycle_ticks;
        self._time_of_day_seconds=_seconds;

        let _phase=self._cycle_tick as f64/_cycle_ticks as f64;
        let _angle=(_phase*std::f64::consts::TAU) as f32;

        self._daylight=_angle.sin().max(0.0).powf(0.65);
        self._star_visibility=1.0-self._daylight;
        self._sun_direction=[_angle.cos(),_angle.sin(),0.0];
        self._is_day=self._daylight>0.01;
    }

    pub fn tick_index(&self)->u64{
        self._tick
    }

    pub fn day(&self)->u64{
        self._day
    }

    pub fn cycle_tick(&self)->u64{
        self._cycle_tick
    }

    pub fn time_of_day_seconds(&self)->f64{
        self._time_of_day_seconds
    }

    pub fn daylight(&self)->f32{
        self._daylight
    }

    pub fn star_visibility(&self)->f32{
        self._star_visibility
    }

    pub fn sun_direction(&self)->[f32;3]{
        self._sun_direction
    }

    pub fn is_day(&self)->bool{
        self._is_day
    }
}
