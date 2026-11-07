use std::collections::{HashMap,HashSet};
use std::f64::consts::FRAC_PI_2;
use glam::DVec3;
use crate::noise::fbm3;

const FACES:[(DVec3,DVec3,DVec3);6]=[
    (
        DVec3::new(1.0,0.0,0.0),
        DVec3::new(0.0,0.0,-1.0),
        DVec3::new(0.0,1.0,0.0),
    ),
    (
        DVec3::new(-1.0,0.0,0.0),
        DVec3::new(0.0,0.0,1.0),
        DVec3::new(0.0,1.0,0.0),
    ),
    (
        DVec3::new(0.0,1.0,0.0),
        DVec3::new(1.0,0.0,0.0),
        DVec3::new(0.0,0.0,-1.0),
    ),
    (
        DVec3::new(0.0,-1.0,0.0),
        DVec3::new(1.0,0.0,0.0),
        DVec3::new(0.0,0.0,1.0),
    ),
    (
        DVec3::new(0.0,0.0,1.0),
        DVec3::new(1.0,0.0,0.0),
        DVec3::new(0.0,1.0,0.0),
    ),
    (
        DVec3::new(0.0,0.0,-1.0),
        DVec3::new(-1.0,0.0,0.0),
        DVec3::new(0.0,1.0,0.0),
    ),
];

type VertexKey=(u8,u32,u32);

#[derive(Debug,Clone)]
pub struct PlanetParams{
    pub radius:f64,
    pub cells_per_face:u32,
    pub chunk_cells:u32,
    pub seed:u32,
    pub amplitude:f64,
    pub wavelength:f64,
}

impl Default for PlanetParams{
    fn default()->Self{
        Self{
            radius:1000.0,
            cells_per_face:1024,
            chunk_cells:32,
            seed:1,
            amplitude:20.0,
            wavelength:250.0,
        }
    }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum FlattenMode{
    Plane,
    Sphere,
}

impl FlattenMode{
    pub fn toggled(self)->Self{
        match self{
            FlattenMode::Plane=>FlattenMode::Sphere,
            FlattenMode::Sphere=>FlattenMode::Plane,
        }
    }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub struct ChunkKey{
    pub face:u8,
    pub cx:u32,
    pub cy:u32,
}

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Edit{
    pub face:u8,
    pub i:u32,
    pub j:u32,
    pub height:f32,
}

#[derive(Debug,Clone)]
pub struct FlattenReport{
    pub vertices:usize,
    pub dirty:Vec<ChunkKey>,
}

pub struct Planet{
    params:PlanetParams,
    chunks_per_face:u32,
    chunk_dirs:Vec<DVec3>,
    chunk_radii:Vec<f64>,
    edits:HashMap<VertexKey,f32>,
    max_edit_height:f32,
}

impl Planet{
    pub fn new(_params:PlanetParams)->Self{
        let _chunk=_params.chunk_cells.max(2);

        let _chunks_per_face=_params.cells_per_face
            .max(_chunk)
            .div_ceil(_chunk);

        let _params=PlanetParams{
            chunk_cells:_chunk,
            cells_per_face:_chunks_per_face*_chunk,
            .._params
        };

        let mut _planet=Self{
            params:_params,
            chunks_per_face:_chunks_per_face,
            chunk_dirs:Vec::new(),
            chunk_radii:Vec::new(),
            edits:HashMap::new(),
            max_edit_height:0.0,
        };

        let _c=_chunk as f64;
        let _total=6*(_chunks_per_face*_chunks_per_face) as usize;

        let mut _dirs=Vec::with_capacity(_total);
        let mut _radii=Vec::with_capacity(_total);

        for _face in 0..6{
            for _cy in 0.._chunks_per_face{
                for _cx in 0.._chunks_per_face{
                    let (_i0,_j0)=(
                        _cx as f64*_c,
                        _cy as f64*_c,
                    );

                    let _center=_planet.dir_at(
                        _face as usize,
                        _i0+_c*0.5,
                        _j0+_c*0.5,
                    );

                    let _corners=[
                        (_i0,_j0),
                        (_i0+_c,_j0),
                        (_i0,_j0+_c),
                        (_i0+_c,_j0+_c),
                    ];

                    let _radius=_corners.iter()
                        .map(|&(_i,_j)|{
                            _center.dot(
                                _planet.dir_at(_face as usize,_i,_j)
                            ).clamp(-1.0,1.0).acos()
                        })
                        .fold(0.0,f64::max)*1.02;

                    _dirs.push(_center);
                    _radii.push(_radius);
                }
            }
        }

        _planet.chunk_dirs=_dirs;
        _planet.chunk_radii=_radii;
        _planet
    }

    pub fn params(&self)->&PlanetParams{
        &self.params
    }

    pub fn radius(&self)->f64{
        self.params.radius
    }

    pub fn cells(&self)->u32{
        self.params.cells_per_face
    }

    pub fn chunk_cells(&self)->u32{
        self.params.chunk_cells
    }

    pub fn chunks_per_face(&self)->u32{
        self.chunks_per_face
    }

    pub fn cell_size(&self)->f64{
        self.params.radius*FRAC_PI_2
            /self.params.cells_per_face as f64
    }

    pub fn max_height(&self)->f32{
        (self.params.amplitude as f32).max(self.max_edit_height)
    }

    pub fn edit_count(&self)->usize{
        self.edits.len()
    }

    pub fn dir_at(&self,_face:usize,_fi:f64,_fj:f64)->DVec3{
        let _n=self.params.cells_per_face as f64;
        let (_normal,_u,_v)=FACES[_face];

        let _tu=((_fi/_n-0.5)*FRAC_PI_2).tan();
        let _tv=((_fj/_n-0.5)*FRAC_PI_2).tan();

        (_normal+_u*_tu+_v*_tv).normalize()
    }

    pub fn vertex_dir(
        &self,
        _face:usize,
        _i:u32,
        _j:u32,
    )->DVec3{
        self.dir_at(_face,_i as f64,_j as f64)
    }

    fn base_height(
        &self,
        _face:usize,
        _i:u32,
        _j:u32,
    )->f64{
        let _dir=self.vertex_dir(_face,_i,_j);
        let _scale=self.params.radius/self.params.wavelength;

        self.params.amplitude
            *fbm3(self.params.seed,_dir*_scale,5)
    }

    pub fn height(
        &self,
        _face:usize,
        _i:u32,
        _j:u32,
    )->f32{
        match self.edits.get(&(_face as u8,_i,_j)){
            Some(&_height)=>_height,
            None=>self.base_height(_face,_i,_j) as f32,
        }
    }

    pub fn is_edited(
        &self,
        _face:usize,
        _i:u32,
        _j:u32,
    )->bool{
        self.edits.contains_key(&(_face as u8,_i,_j))
    }

    pub fn vertex_position(
        &self,
        _face:usize,
        _i:u32,
        _j:u32,
    )->DVec3{
        self.vertex_dir(_face,_i,_j)
            *(self.params.radius+self.height(_face,_i,_j) as f64)
    }

    fn face_params(_dir:DVec3)->(usize,f64,f64){
        let (_ax,_ay,_az)=(
            _dir.x.abs(),
            _dir.y.abs(),
            _dir.z.abs(),
        );

        let _face=if _ax>=_ay&&_ax>=_az{
            if _dir.x>0.0{0}else{1}
        }else if _ay>=_az{
            if _dir.y>0.0{2}else{3}
        }else if _dir.z>0.0{
            4
        }else{
            5
        };

        let (_n,_u,_v)=FACES[_face];
        let _d=_dir.dot(_n);

        let _a=(_dir.dot(_u)/_d).atan();
        let _b=(_dir.dot(_v)/_d).atan();

        (
            _face,
            _a/FRAC_PI_2+0.5,
            _b/FRAC_PI_2+0.5,
        )
    }

    pub fn surface_height_at(&self,_dir:DVec3)->f64{
        let _n=self.params.cells_per_face;
        let (_face,_s,_t)=Self::face_params(_dir);
        let _max=_n as f64;

        let _fx=(_s*_max).clamp(0.0,_max);
        let _fz=(_t*_max).clamp(0.0,_max);

        let _i0=(_fx.floor() as u32).min(_n-1);
        let _j0=(_fz.floor() as u32).min(_n-1);

        let (_tx,_tz)=(
            _fx-_i0 as f64,
            _fz-_j0 as f64,
        );

        let _h=|_i:u32,_j:u32|{
            self.height(_face,_i,_j) as f64
        };

        let (
            _h00,
            _h10,
            _h01,
            _h11,
        )=(
            _h(_i0,_j0),
            _h(_i0+1,_j0),
            _h(_i0,_j0+1),
            _h(_i0+1,_j0+1),
        );

        if _tx+_tz<=1.0{
            _h00+(_h10-_h00)*_tx+(_h01-_h00)*_tz
        }else{
            _h11+(_h01-_h11)*(1.0-_tx)
                +(_h10-_h11)*(1.0-_tz)
        }
    }

    pub fn raycast(
        &self,
        _origin:DVec3,
        _dir:DVec3,
        _max_dist:f64,
    )->Option<DVec3>{
        let _dir=_dir.normalize();

        let _outer=self.params.radius
            +self.max_height() as f64
            +1.0;

        let _b=_origin.dot(_dir);
        let _c=_origin.length_squared()-_outer*_outer;
        let _disc=_b*_b-_c;

        if _disc<0.0{
            return None;
        }

        let _sq=_disc.sqrt();
        let _t_start=(-_b-_sq).max(0.0);
        let _t_end=(-_b+_sq).min(_max_dist);

        if _t_end<_t_start{
            return None;
        }

        let _above=|_t:f64|{
            let _p=_origin+_dir*_t;
            let _r=_p.length();

            _r-(self.params.radius+self.surface_height_at(_p/_r))
        };

        if _above(_t_start)<=0.0{
            return None;
        }

        let _step=(self.cell_size()*0.5).max(0.05);
        let (mut _prev,mut _t)=(_t_start,_t_start);

        while _t<_t_end{
            _t=(_t+_step).min(_t_end);

            if _above(_t)<=0.0{
                let (mut _lo,mut _hi)=(_prev,_t);

                for _ in 0..30{
                    let _mid=0.5*(_lo+_hi);

                    if _above(_mid)>0.0{
                        _lo=_mid;
                    }else{
                        _hi=_mid;
                    }
                }

                return Some(_origin+_dir*_hi);
            }

            _prev=_t;
        }

        None
    }

    fn chunk_index(&self,_key:ChunkKey)->usize{
        let _nc=self.chunks_per_face;

        (
            _key.face as u32*_nc*_nc
            +_key.cy*_nc
            +_key.cx
        ) as usize
    }

    pub fn chunks_near(
        &self,
        _dir:DVec3,
        _max_angle:f64,
    )->Vec<(ChunkKey,f64)>{
        let _dir=_dir.normalize();
        let _nc=self.chunks_per_face;
        let _per=(_nc*_nc) as usize;

        let mut _out=Vec::new();

        for (_idx,(_center,&_radius)) in self.chunk_dirs
            .iter()
            .zip(&self.chunk_radii)
            .enumerate()
        {
            let _angle=_center.dot(_dir)
                .clamp(-1.0,1.0)
                .acos();

            if _angle-_radius<=_max_angle{
                let _rem=(_idx%_per) as u32;

                _out.push((
                    ChunkKey{
                        face:(_idx/_per) as u8,
                        cx:_rem%_nc,
                        cy:_rem/_nc,
                    },
                    _angle,
                ));
            }
        }

        _out.sort_by(|_a,_b|_a.1.total_cmp(&_b.1));
        _out
    }

    pub fn chunk_gap(
        &self,
        _key:ChunkKey,
        _dir:DVec3,
    )->f64{
        let _idx=self.chunk_index(_key);

        self.chunk_dirs[_idx]
            .dot(_dir.normalize())
            .clamp(-1.0,1.0)
            .acos()
            -self.chunk_radii[_idx]
    }

    fn mark_dirty(
        &self,
        _face:u8,
        _i:u32,
        _j:u32,
        _out:&mut HashSet<ChunkKey>,
    ){
        let _n=self.params.cells_per_face;
        let _c=self.params.chunk_cells;
        let _nc=self.chunks_per_face;

        let _range=|_v:u32|{
            (
                _v.saturating_sub(1)/_c,
                (_v/_c).min(_nc-1),
            )
        };

        let (_ilo,_)=_range(_i.saturating_sub(1));
        let (_, _ihi)=_range((_i+1).min(_n));
        let (_jlo,_)=_range(_j.saturating_sub(1));
        let (_, _jhi)=_range((_j+1).min(_n));

        for _cy in _jlo..=_jhi{
            for _cx in _ilo..=_ihi{
                _out.insert(ChunkKey{
                    face:_face,
                    cx:_cx,
                    cy:_cy,
                });
            }
        }
    }

    pub fn flatten(
        &mut self,
        _center:DVec3,
        _radius:f64,
        _margin:f64,
        _mode:FlattenMode,
    )->FlattenReport{
        let _planet_radius=self.params.radius;
        let _center_dir=_center.normalize();
        let _level=_center.length();
        let _radius=_radius.max(0.0);
        let _margin=_margin.max(0.0);

        let _max_angle=((_radius+_margin)/_planet_radius).min(0.6);
        let _cos_limit=_max_angle.cos();
        let _chunk=self.params.chunk_cells;

        let mut _updates:HashMap<VertexKey,f32>=HashMap::new();

        for (_key,_) in self.chunks_near(_center_dir,_max_angle){
            let (_i0,_j0)=(
                _key.cx*_chunk,
                _key.cy*_chunk,
            );

            for _j in _j0..=_j0+_chunk{
                for _i in _i0..=_i0+_chunk{
                    let _vertex_key=(_key.face,_i,_j);

                    if _updates.contains_key(&_vertex_key){
                        continue;
                    }

                    let _dir=self.vertex_dir(_key.face as usize,_i,_j);
                    let _cos_angle=_dir.dot(_center_dir);

                    if _cos_angle<_cos_limit{
                        continue;
                    }

                    let _distance=_cos_angle
                        .clamp(-1.0,1.0)
                        .acos()
                        *_planet_radius;

                    let _weight=if _distance<=_radius{
                        1.0
                    }else if _margin>0.0{
                        let _t=((_distance-_radius)/_margin)
                            .clamp(0.0,1.0);

                        let _smooth=_t*_t*_t
                            *(_t*(_t*6.0-15.0)+10.0);

                        1.0-_smooth
                    }else{
                        0.0
                    };

                    if _weight<=0.0{
                        continue;
                    }

                    let _target_radius=match _mode{
                        FlattenMode::Plane=>_level/_cos_angle,
                        FlattenMode::Sphere=>_level,
                    };

                    let _old=self.height(
                        _key.face as usize,
                        _i,
                        _j,
                    ) as f64;

                    let _new=_old
                        +(_target_radius-_planet_radius-_old)*_weight;

                    _updates.insert(_vertex_key,_new as f32);
                }
            }
        }

        let mut _dirty=HashSet::new();

        for (&(_face,_i,_j),&_height) in &_updates{
            self.edits.insert((_face,_i,_j),_height);
            self.max_edit_height=self.max_edit_height.max(_height);

            self.mark_dirty(
                _face,
                _i,
                _j,
                &mut _dirty,
            );
        }

        FlattenReport{
            vertices:_updates.len(),
            dirty:_dirty.into_iter().collect(),
        }
    }

    pub fn edits(&self)->Vec<Edit>{
        let mut _edits:Vec<Edit>=self.edits
            .iter()
            .map(|(&(_face,_i,_j),&_height)|{
                Edit{
                    face:_face,
                    i:_i,
                    j:_j,
                    height:_height,
                }
            })
            .collect();

        _edits.sort_by_key(|_edit|{
            (_edit.face,_edit.i,_edit.j)
        });

        _edits
    }

    pub fn apply_edits(&mut self,_edits:&[Edit])->Vec<ChunkKey>{
        let mut _dirty=HashSet::new();

        for _edit in _edits{
            self.edits.insert(
                (_edit.face,_edit.i,_edit.j),
                _edit.height,
            );

            self.max_edit_height=self.max_edit_height.max(_edit.height);

            self.mark_dirty(
                _edit.face,
                _edit.i,
                _edit.j,
                &mut _dirty,
            );
        }

        _dirty.into_iter().collect()
    }

    pub fn reset(&mut self)->Vec<ChunkKey>{
        let mut _dirty=HashSet::new();
        let _keys:Vec<VertexKey>=self.edits.keys().copied().collect();

        for (_face,_i,_j) in _keys{
            self.mark_dirty(
                _face,
                _i,
                _j,
                &mut _dirty,
            );
        }

        self.edits.clear();
        self.max_edit_height=0.0;

        _dirty.into_iter().collect()
    }
}

#[cfg(test)]
mod tests{
    use super::*;

    fn small()->Planet{
        Planet::new(PlanetParams{
            radius:100.0,
            cells_per_face:32,
            chunk_cells:8,
            seed:7,
            amplitude:5.0,
            wavelength:40.0,
        })
    }

    fn key(_d:DVec3)->(i64,i64,i64){
        (
            (_d.x*1e6).round() as i64,
            (_d.y*1e6).round() as i64,
            (_d.z*1e6).round() as i64,
        )
    }

    fn drop_point(_planet:&Planet)->DVec3{
        _planet.raycast(
            DVec3::new(0.0,150.0,0.0),
            DVec3::new(0.0,-1.0,0.0),
            500.0,
        ).expect("ray should hit the planet")
    }

    fn dist(
        _planet:&Planet,
        _dir:DVec3,
        _center:DVec3,
    )->f64{
        _dir.dot(_center)
            .clamp(-1.0,1.0)
            .acos()
            *_planet.radius()
    }

    fn containing(
        _planet:&Planet,
        _face:u8,
        _i:u32,
        _j:u32,
    )->Vec<ChunkKey>{
        let (_c,_nc)=(
            _planet.chunk_cells(),
            _planet.chunks_per_face(),
        );

        let mut _out=Vec::new();

        for _cx in 0.._nc{
            for _cy in 0.._nc{
                if _cx*_c<=_i
                    &&_i<=(_cx+1)*_c
                    &&_cy*_c<=_j
                    &&_j<=(_cy+1)*_c
                {
                    _out.push(ChunkKey{
                        face:_face,
                        cx:_cx,
                        cy:_cy,
                    });
                }
            }
        }

        _out
    }

    #[test]
    fn face_axes_are_right_handed(){
        for (_n,_u,_v) in FACES{
            assert!((_u.cross(_v)-_n).length()<1e-12);
        }
    }

    #[test]
    fn cube_sphere_has_6n2_plus_2_unique_points(){
        let _planet=small();
        let _n=_planet.cells();
        let mut _set=HashSet::new();

        for _face in 0..6{
            for _j in 0..=_n{
                for _i in 0..=_n{
                    let _dir=_planet.vertex_dir(_face,_i,_j);

                    assert!((_dir.length()-1.0).abs()<1e-12);

                    _set.insert(key(_dir));
                }
            }
        }

        assert_eq!(
            _set.len(),
            6*(_n as usize)*(_n as usize)+2,
        );
    }

    #[test]
    fn surface_height_matches_vertex_heights(){
        let _planet=small();
        let _n=_planet.cells();

        for _face in 0..6{
            for _j in 0..=_n{
                for _i in 0..=_n{
                    let _height=_planet.surface_height_at(
                        _planet.vertex_dir(_face,_i,_j)
                    );

                    assert!(
                        (_height-_planet.height(_face,_i,_j) as f64).abs()<1e-3
                    );
                }
            }
        }
    }

    #[test]
    fn raycast_hits_surface_and_misses_when_pointing_away(){
        let _planet=small();
        let _hit=drop_point(&_planet);

        let _expected=_planet.radius()
            +_planet.surface_height_at(_hit.normalize());

        assert!((_hit.length()-_expected).abs()<1e-3);

        assert!(
            _planet.raycast(
                DVec3::new(0.0,150.0,0.0),
                DVec3::new(0.0,1.0,0.0),
                500.0,
            ).is_none()
        );
    }

    #[test]
    fn flatten_plane_makes_the_area_planar(){
        let mut _planet=small();
        let _hit=drop_point(&_planet);
        let (_radius,_margin)=(15.0,8.0);

        _planet.flatten(
            _hit,
            _radius,
            _margin,
            FlattenMode::Plane,
        );

        let (_center,_level,_n)=(
            _hit.normalize(),
            _hit.length(),
            _planet.cells(),
        );

        let mut _checked=0;

        for _face in 0..6{
            for _j in 0..=_n{
                for _i in 0..=_n{
                    let _dir=_planet.vertex_dir(_face,_i,_j);

                    if dist(&_planet,_dir,_center)<=_radius*0.95{
                        assert!(
                            (
                                _planet.vertex_position(_face,_i,_j)
                                    .dot(_center)-_level
                            ).abs()<1e-3
                        );

                        _checked+=1;
                    }
                }
            }
        }

        assert!(_checked>10);
    }

    #[test]
    fn flatten_sphere_keeps_constant_radius(){
        let mut _planet=small();
        let _hit=drop_point(&_planet);
        let (_radius,_margin)=(15.0,8.0);

        _planet.flatten(
            _hit,
            _radius,
            _margin,
            FlattenMode::Sphere,
        );

        let (_center,_level,_n)=(
            _hit.normalize(),
            _hit.length(),
            _planet.cells(),
        );

        for _face in 0..6{
            for _j in 0..=_n{
                for _i in 0..=_n{
                    let _dir=_planet.vertex_dir(_face,_i,_j);

                    if dist(&_planet,_dir,_center)<=_radius*0.95{
                        assert!(
                            (
                                _planet.vertex_position(_face,_i,_j).length()
                                -_level
                            ).abs()<1e-3
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn flatten_leaves_far_vertices_untouched(){
        let mut _planet=small();
        let _reference=small();
        let _hit=drop_point(&_planet);

        _planet.flatten(
            _hit,
            10.0,
            5.0,
            FlattenMode::Plane,
        );

        let (_center,_n)=(
            _hit.normalize(),
            _planet.cells(),
        );

        for _face in 0..6{
            for _j in 0..=_n{
                for _i in 0..=_n{
                    let _dir=_planet.vertex_dir(_face,_i,_j);

                    if dist(&_planet,_dir,_center)>15.5{
                        assert_eq!(
                            _planet.height(_face,_i,_j),
                            _reference.height(_face,_i,_j),
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn seams_stay_consistent_after_flatten_near_a_cube_corner(){
        let mut _planet=small();

        let _center=DVec3::new(1.0,1.0,1.0).normalize()
            *(_planet.radius()+2.0);

        _planet.flatten(
            _center,
            20.0,
            10.0,
            FlattenMode::Plane,
        );

        let _n=_planet.cells();

        let mut _map:HashMap<(i64,i64,i64),(f32,f32)>=HashMap::new();

        for _face in 0..6{
            for _j in 0..=_n{
                for _i in 0..=_n{
                    let _height=_planet.height(_face,_i,_j);

                    let _entry=_map.entry(key(
                        _planet.vertex_dir(_face,_i,_j)
                    )).or_insert((_height,_height));

                    _entry.0=_entry.0.min(_height);
                    _entry.1=_entry.1.max(_height);
                }
            }
        }

        for (_low,_high) in _map.values(){
            assert!(_high-_low<1e-4);
        }
    }

    #[test]
    fn edits_roundtrip_and_reset_reports_dirty_chunks(){
        let mut _a=small();
        let _hit=drop_point(&_a);

        _a.flatten(
            _hit,
            12.0,
            6.0,
            FlattenMode::Sphere,
        );

        let _edits=_a.edits();
        assert!(!_edits.is_empty());

        let mut _b=small();
        assert!(_b.edits().is_empty());

        let _dirty_on_load=_b.apply_edits(&_edits);
        assert!(!_dirty_on_load.is_empty());

        let _n=_a.cells();

        for _face in 0..6{
            for _j in 0..=_n{
                for _i in 0..=_n{
                    assert_eq!(
                        _a.height(_face,_i,_j),
                        _b.height(_face,_i,_j),
                    );
                }
            }
        }

        let _dirty_on_reset=_a.reset();

        assert!(!_dirty_on_reset.is_empty());
        assert!(_a.edits().is_empty());
    }

    #[test]
    fn chunks_near_never_misses_a_chunk_with_vertices_in_the_cap(){
        let _planet=small();
        let _n=_planet.cells();

        let _caps=[
            (DVec3::new(0.0,1.0,0.0),0.2),
            (DVec3::new(1.0,1.0,1.0),0.4),
            (DVec3::new(0.3,-0.2,0.9),0.55),
            (DVec3::new(-1.0,0.2,0.1),0.1),
        ];

        for (_center_dir,_max_angle) in _caps{
            let _center_dir=_center_dir.normalize();

            let _near:HashSet<ChunkKey>=_planet
                .chunks_near(_center_dir,_max_angle)
                .into_iter()
                .map(|(_key,_)|_key)
                .collect();

            for _face in 0..6u8{
                for _j in 0..=_n{
                    for _i in 0..=_n{
                        let _angle=_planet
                            .vertex_dir(_face as usize,_i,_j)
                            .dot(_center_dir)
                            .clamp(-1.0,1.0)
                            .acos();

                        if _angle<=_max_angle{
                            assert!(
                                containing(&_planet,_face,_i,_j)
                                    .iter()
                                    .any(|_key|_near.contains(_key))
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn chunks_near_is_sorted_and_selective(){
        let _planet=small();

        let _near=_planet.chunks_near(
            DVec3::new(0.0,1.0,0.0),
            0.2,
        );

        let _total=6*(
            _planet.chunks_per_face()
            *_planet.chunks_per_face()
        ) as usize;

        assert!(!_near.is_empty()&&_near.len()<_total);

        assert!(
            _near.windows(2).all(|_window|{
                _window[0].1<=_window[1].1
            })
        );
    }

    #[test]
    fn dirty_chunks_cover_edits_and_their_neighbours(){
        let mut _planet=small();
        let _hit=drop_point(&_planet);

        let _report=_planet.flatten(
            _hit,
            12.0,
            6.0,
            FlattenMode::Plane,
        );

        let _dirty:HashSet<ChunkKey>=_report.dirty.into_iter().collect();
        let _n=_planet.cells() as i32;

        for _edit in _planet.edits(){
            for _di in -1..=1{
                for _dj in -1..=1{
                    let _i=(_edit.i as i32+_di)
                        .clamp(0,_n) as u32;

                    let _j=(_edit.j as i32+_dj)
                        .clamp(0,_n) as u32;

                    for _key in containing(
                        &_planet,
                        _edit.face,
                        _i,
                        _j,
                    ){
                        assert!(
                            _dirty.contains(&_key),
                            "chunk {:?} was not marked dirty",
                            _key,
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn huge_planet_is_cheap_to_create(){
        let _planet=Planet::new(PlanetParams{
            radius:3000.0,
            cells_per_face:4096,
            chunk_cells:32,
            seed:1,
            amplitude:40.0,
            wavelength:500.0,
        });

        assert_eq!(_planet.chunks_per_face(),128);
        assert_eq!(_planet.edit_count(),0);

        let _near=_planet.chunks_near(
            DVec3::new(0.3,0.8,-0.5),
            250.0/3000.0,
        );

        assert!(!_near.is_empty()&&_near.len()<400);
    }
}