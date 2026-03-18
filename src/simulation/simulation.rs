use rand::{RngExt, SeedableRng};

use crate::simulation::{matrix::Matrix, rule::Rule};

pub type DataType = f64;

#[derive(Debug, Clone)]
pub struct Field {
    pub height: Matrix<DataType>,
    pub velocity: Matrix<DataType>,
}

#[derive(Debug, Clone, Copy)]
pub struct SimulationConfig {
    pub grid_size: (usize, usize),
    pub field_count: usize,
    pub rule_count: usize,
    pub time_step: DataType,
    pub zero_tension: DataType,
    pub dampening: DataType,
    pub elasticity: DataType,
    pub seed: Option<[u8; 32]>,
}

#[derive(Debug, Clone, Copy)]
pub struct MouseInfo {
    pub last_clicked_cell: Option<(usize, usize)>,
    pub scale: f32,
}

#[derive(Debug)]
pub struct Simulation {
    pub(super) config: SimulationConfig,
    //pub(super) rng: rand::rngs::ChaCha20Rng,
    pub(super) mouse_info: MouseInfo,
    pub(super) rules: Vec<Rule>,
    pub(super) fields: Vec<Field>,
}

impl Simulation {
    fn rng_init_matrix(rng: &mut rand::rngs::ChaCha20Rng, rows: usize, cols: usize) -> Matrix<DataType> {
        let mut ret = Matrix::new(rows, cols, 0.0);
        for i in 0..rows {
            for j in 0..cols {
                ret[(i, j)] = rng.random_range(-1.0..1.0);
            }
        }
        ret
    }

    pub fn new(config: SimulationConfig) -> Self {
        let (rows, cols) = config.grid_size;
        let mut rng = match config.seed {
            Some(seed) => rand::rngs::ChaCha20Rng::from_seed(seed),
            None => rand::make_rng(),
        };
        let mut fields = Vec::with_capacity(config.field_count);
        for _ in 0..config.field_count {
            let field = Field {
                height: Self::rng_init_matrix(&mut rng, rows, cols),
                velocity: Matrix::new(rows, cols, 0.0),
            };
            fields.push(field);
        }
        let mut rules = Vec::with_capacity(config.rule_count);
        for _ in 0..config.rule_count {
            let src_field = rng.random_range(0..config.field_count);
            let dst_field = rng.random_range(0..config.field_count);
            let strength = rng.random_range(-1.0..1.0);
            rules.push(Rule::Attraction { src_field, dst_field, strength });
        }
        Self {
            config,
            //rng,
            rules,
            mouse_info: MouseInfo { last_clicked_cell: None, scale: 1.0 },
            fields,
        }
    }

    pub fn step(&mut self) {
        for row in 0..self.config.grid_size.0 {
            for col in 0..self.config.grid_size.1 {
                for rule in &self.rules {
                    match rule {
                        Rule::Attraction { src_field, dst_field, strength } => {
                            //let src_height = self.fields[*src_field].height[(row, col)];
                            let dst_height = self.fields[*dst_field].height[(row, col)];
                            let target = self.fields[*src_field].height.neighbor_weighted_average(row, col);
                            let force = strength * (target - dst_height);
                            self.fields[*dst_field].velocity[(row, col)] += force * self.config.time_step;
                        }
                    }
                }

                for i in 0..self.fields.len() {
                    if self.fields[i].height.is_boundary(row, col) {
                        self.fields[i].velocity[(row, col)] = 0.0;
                        self.fields[i].height[(row, col)] = 0.0;
                        continue;
                    }


                    let height = self.fields[i].height[(row, col)];
                    let velocity = self.fields[i].velocity[(row, col)];
                    let neighbor_avg = self.fields[i].height.neighbor_weighted_average(row, col);
                    let mut force = self.config.elasticity * (neighbor_avg - height);
                    force -= self.config.dampening * velocity;
                    // apply infinite force when height is nearing +/- 1 to prevent it from going out of bounds
                    force -= self.config.zero_tension / (1.0 - height * height).max(0.01) * height.signum();
                    
                    force = force.clamp(-1.0, 1.0);

                    self.fields[i].velocity[(row, col)] = velocity + force * self.config.time_step;
                    // self.fields[i].velocity[(row, col)] = self.fields[i].velocity[(row, col)].clamp(-1.0, 1.0);
                    self.fields[i].height[(row, col)] = height + self.fields[i].velocity[(row, col)] * self.config.time_step;
                    self.fields[i].height[(row, col)] = self.fields[i].height[(row, col)].clamp(-1.0, 1.0);
                }
            }
        }
    }
}