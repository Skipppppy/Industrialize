use crate::terrain::HeightGrid;

/// Настройки движения. Числа подбираются «на ощупь».
pub struct PlayerParams {
    pub walk_speed: f32,   // м/с
    pub sprint_speed: f32, // м/с
    pub jump_speed: f32,   // начальная вертикальная скорость прыжка
    pub gravity: f32,      // м/с²
    pub step_height: f32,  // насколько можно «спуститься» и остаться на земле
    pub edge_margin: f32,  // отступ от края мира
}

impl Default for PlayerParams {
    fn default() -> Self {
        Self {
            walk_speed: 5.0,
            sprint_speed: 9.0,
            jump_speed: 7.0,
            gravity: 22.0,
            step_height: 0.4,
            edge_margin: 1.0,
        }
    }
}

/// Что игрок хочет сделать в этом кадре. UI/клавиатура превращают нажатия сюда.
#[derive(Debug, Default, Clone, Copy)]
pub struct PlayerInput {
    pub forward: f32, // -1..1 (W = 1, S = -1)
    pub right: f32,   // -1..1 (D = 1, A = -1)
    pub jump: bool,
    pub sprint: bool,
    pub yaw: f32, // куда повёрнут игрок (радианы)
}

/// Состояние игрока. `pos` — положение НОГ.
#[derive(Debug, Clone)]
pub struct Player {
    pub pos: [f32; 3],
    pub vel_y: f32,
    pub on_ground: bool,
}

impl Player {
    pub fn new(pos: [f32; 3]) -> Self {
        Self {
            pos,
            vel_y: 0.0,
            on_ground: false,
        }
    }

    pub fn step(&mut self, input: &PlayerInput, dt: f32, world: &HeightGrid, p: &PlayerParams) {
        // 1) Горизонталь. При yaw = 0 «вперёд» это -Z (так устроен Bevy).
        let (sin, cos) = input.yaw.sin_cos();
        let mut mx = -sin * input.forward + cos * input.right;
        let mut mz = -cos * input.forward - sin * input.right;
        let len = (mx * mx + mz * mz).sqrt();
        if len > 1.0 {
            // по диагонали не быстрее, чем прямо
            mx /= len;
            mz /= len;
        }
        let speed = if input.sprint {
            p.sprint_speed
        } else {
            p.walk_speed
        };

        // не даём выйти за край мира
        let min = p.edge_margin;
        let max = (world.extent() - p.edge_margin).max(min);
        self.pos[0] = (self.pos[0] + mx * speed * dt).clamp(min, max);
        self.pos[2] = (self.pos[2] + mz * speed * dt).clamp(min, max);

        // 2) Прыжок только с земли
        let was_on_ground = self.on_ground;
        if input.jump && was_on_ground {
            self.vel_y = p.jump_speed;
        }

        // 3) Гравитация
        self.vel_y -= p.gravity * dt;
        self.pos[1] += self.vel_y * dt;

        // 4) Коллизия с землёй
        let ground = world.height_at(self.pos[0], self.pos[2]);
        if self.pos[1] <= ground {
            // приземлились или упёрлись в склон
            self.pos[1] = ground;
            self.vel_y = 0.0;
            self.on_ground = true;
        } else if was_on_ground && self.vel_y <= 0.0 && self.pos[1] - ground <= p.step_height {
            // спускаемся по склону: «прилипаем» к земле, а не летим по ступенькам
            self.pos[1] = ground;
            self.vel_y = 0.0;
            self.on_ground = true;
        } else {
            self.on_ground = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::demo_height;

    const DT: f32 = 1.0 / 60.0;

    fn flat() -> HeightGrid {
        HeightGrid::from_fn(129, 1.0, |_, _| 0.0)
    }

    fn run(p: &mut Player, input: PlayerInput, frames: usize, world: &HeightGrid) {
        let params = PlayerParams::default();
        for _ in 0..frames {
            p.step(&input, DT, world, &params);
        }
    }

    #[test]
    fn falls_and_lands_on_ground() {
        let w = flat();
        let mut p = Player::new([64.0, 10.0, 64.0]);
        run(&mut p, PlayerInput::default(), 120, &w);
        assert!(p.on_ground);
        assert!(p.pos[1].abs() < 1e-5);
    }

    #[test]
    fn forward_at_yaw_zero_moves_minus_z() {
        let w = flat();
        let mut p = Player::new([64.0, 0.0, 64.0]);
        run(
            &mut p,
            PlayerInput {
                forward: 1.0,
                ..Default::default()
            },
            60,
            &w,
        );
        assert!(p.pos[2] < 64.0 - 4.0);
        assert!((p.pos[0] - 64.0).abs() < 1e-4);
    }

    #[test]
    fn yaw_rotates_movement_direction() {
        let w = flat();
        let mut p = Player::new([64.0, 0.0, 64.0]);
        let input = PlayerInput {
            forward: 1.0,
            yaw: std::f32::consts::FRAC_PI_2,
            ..Default::default()
        };
        run(&mut p, input, 60, &w);
        assert!(p.pos[0] < 64.0 - 4.0); // повернулись на 90° — идём в -X
    }

    #[test]
    fn sprint_is_faster_than_walk() {
        let w = flat();
        let mut a = Player::new([64.0, 0.0, 64.0]);
        let mut b = Player::new([64.0, 0.0, 64.0]);
        run(
            &mut a,
            PlayerInput {
                forward: 1.0,
                ..Default::default()
            },
            60,
            &w,
        );
        run(
            &mut b,
            PlayerInput {
                forward: 1.0,
                sprint: true,
                ..Default::default()
            },
            60,
            &w,
        );
        assert!(64.0 - b.pos[2] > 64.0 - a.pos[2]);
    }

    #[test]
    fn jump_goes_up_comes_back_and_has_no_double_jump() {
        let w = flat();
        let params = PlayerParams::default();
        let mut p = Player::new([64.0, 0.0, 64.0]);
        run(&mut p, PlayerInput::default(), 2, &w);
        assert!(p.on_ground);

        // держим прыжок зажатым полсекунды: взлетаем один раз, в воздухе не прыгаем
        let hold = PlayerInput {
            jump: true,
            ..Default::default()
        };
        let mut max_y = 0.0f32;
        for _ in 0..30 {
            p.step(&hold, DT, &w, &params);
            max_y = max_y.max(p.pos[1]);
        }
        assert!(max_y > 0.5 && max_y < 1.3, "max_y = {max_y}");

        run(&mut p, PlayerInput::default(), 120, &w);
        assert!(p.on_ground);
    }

    #[test]
    fn cannot_leave_the_world() {
        let w = flat();
        let mut p = Player::new([64.0, 0.0, 64.0]);
        run(
            &mut p,
            PlayerInput {
                forward: 1.0,
                sprint: true,
                ..Default::default()
            },
            1000,
            &w,
        );
        assert!(p.pos[2] >= PlayerParams::default().edge_margin - 1e-4);
    }

    #[test]
    fn walks_up_and_down_slopes_staying_on_ground() {
        let up = HeightGrid::from_fn(129, 1.0, |x, _| x * 0.2);
        let mut p = Player::new([10.0, 2.0, 64.0]);
        run(
            &mut p,
            PlayerInput {
                right: 1.0,
                ..Default::default()
            },
            120,
            &up,
        );
        assert!((p.pos[1] - up.height_at(p.pos[0], p.pos[2])).abs() < 1e-4);

        let down = HeightGrid::from_fn(129, 1.0, |x, _| 30.0 - x * 0.2);
        let params = PlayerParams::default();
        let mut p = Player::new([10.0, 28.0, 64.0]);
        run(&mut p, PlayerInput::default(), 5, &down); // приземлиться
        let walk = PlayerInput {
            right: 1.0,
            ..Default::default()
        };
        for _ in 0..120 {
            p.step(&walk, DT, &down, &params);
            assert!(p.on_ground, "оторвался от земли на спуске");
        }
    }

    #[test]
    fn never_sinks_below_terrain() {
        let w = HeightGrid::from_fn(129, 1.0, demo_height);
        let params = PlayerParams::default();
        let mut p = Player::new([64.0, 20.0, 64.0]);
        let input = PlayerInput {
            forward: 1.0,
            right: 0.5,
            sprint: true,
            jump: true,
            yaw: 0.7,
        };
        for _ in 0..1200 {
            p.step(&input, DT, &w, &params);
            assert!(p.pos[1] + 1e-4 >= w.height_at(p.pos[0], p.pos[2]));
        }
    }
}
