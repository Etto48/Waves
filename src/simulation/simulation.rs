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

    fn rng_init_kernel(rng: &mut rand::rngs::ChaCha20Rng, fields: usize) -> Vec<Matrix<DataType>> {
        let mut kernels = Vec::with_capacity(fields);
        for _ in 0..fields {
            let mut kernel = Matrix::new(3, 3, 0.0);
            // let sum = kernel.sum();
            // kernel -= sum / 9.0; // normalize to have zero sum
            // make the matrix symmetric
            let center = rng.random_range(-1.0..1.0);
            let adjacent = rng.random_range(-1.0..1.0);
            let diagonal = rng.random_range(-1.0..1.0);
            kernel[(1, 1)] = center;
            kernel[(0, 1)] = adjacent;
            kernel[(1, 0)] = adjacent;
            kernel[(1, 2)] = adjacent;
            kernel[(2, 1)] = adjacent;
            kernel[(0, 0)] = diagonal;
            kernel[(0, 2)] = diagonal;
            kernel[(2, 0)] = diagonal;
            kernel[(2, 2)] = diagonal;
            println!("{}", kernel);
            kernels.push(kernel);
        }
        kernels
    }
        

    pub fn new(mut config: SimulationConfig) -> Self {
        let (rows, cols) = config.grid_size;
        let mut rng = match config.seed {
            Some(seed) => rand::rngs::ChaCha20Rng::from_seed(seed),
            None => rand::make_rng(),
        };
        let seed = rng.get_seed();
        config.seed = Some(seed);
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
            let rule_type = rng.random_range(0..2);
            let rule = match rule_type {
                0 => Rule::Attraction { src_field, dst_field, strength },
                1 => Rule::Convolution { dst_field, kernel: Self::rng_init_kernel(&mut rng, config.field_count) },
                // 2 => Rule::Integral { src_field, dst_field, strength },
                // 3 => Rule::Derivative { src_field, dst_field, strength },
                _ => unreachable!(),
            };
            rules.push(rule);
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
                            let src_height = self.fields[*src_field].height.neighbor_weighted_average(row, col);
                            let dst_height = self.fields[*dst_field].height[(row, col)];
                            let force = strength * (src_height - dst_height);
                            self.fields[*dst_field].velocity[(row, col)] += force * self.config.time_step;
                        }
                        Rule::Convolution { dst_field, kernel } => {
                            let mut force = 0.0;
                            for k in 0..kernel.len() {
                                force += self.fields[k].height.apply_kernel(row, col, &kernel[k]);
                            }
                            self.fields[*dst_field].velocity[(row, col)] += force * self.config.time_step;
                        }
                        Rule::Integral { src_field, dst_field, strength } => {
                            let src_velocity = self.fields[*src_field].velocity.neighbor_weighted_average(row, col);
                            let dst_height = self.fields[*dst_field].velocity[(row, col)];
                            let force = strength * (src_velocity - dst_height);
                            self.fields[*dst_field].velocity[(row, col)] += force * self.config.time_step;
                        }
                        Rule::Derivative { src_field, dst_field, strength } => {
                            let src_height = self.fields[*src_field].height.neighbor_weighted_average(row, col);
                            let dst_velocity = self.fields[*dst_field].velocity[(row, col)];
                            let force = strength * (src_height - dst_velocity);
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
                    //self.fields[i].velocity[(row, col)] = self.fields[i].velocity[(row, col)].clamp(-1.0, 1.0);
                    self.fields[i].height[(row, col)] = height + self.fields[i].velocity[(row, col)] * self.config.time_step;
                    self.fields[i].height[(row, col)] = self.fields[i].height[(row, col)].clamp(-1.0, 1.0);
                }
            }
        }

        // Preserve total energy
        let mut total_energy = 0.0;
        for i in 0..self.fields.len() {
            for row in 0..self.config.grid_size.0 {
                for col in 0..self.config.grid_size.1 {
                    let height = self.fields[i].height[(row, col)];
                    let velocity = self.fields[i].velocity[(row, col)];
                    total_energy += height * height + velocity * velocity;
                }
            }
        }
        let energy_scale = (total_energy / (self.config.grid_size.0 * self.config.grid_size.1) as f64).sqrt();
        if energy_scale > 0.0 {
            for i in 0..self.fields.len() {
                for row in 0..self.config.grid_size.0 {
                    for col in 0..self.config.grid_size.1 {
                        self.fields[i].height[(row, col)] /= energy_scale;
                        self.fields[i].velocity[(row, col)] /= energy_scale;
                    }
                }
            }
        }
    }
}

impl std::fmt::Display for Simulation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Simulation:")?;
        writeln!(f, "  Grid Size: {}x{}", self.config.grid_size.0, self.config.grid_size.1)?;
        writeln!(f, "  Field Count: {}", self.config.field_count)?;
        writeln!(f, "  Rule Count: {}", self.config.rule_count)?;
        writeln!(f, "  Time Step: {}", self.config.time_step)?;
        writeln!(f, "  Zero Tension: {}", self.config.zero_tension)?;
        writeln!(f, "  Dampening: {}", self.config.dampening)?;
        writeln!(f, "  Elasticity: {}", self.config.elasticity)?;
        writeln!(f, "  Seed: {:?}", self.config.seed)?;
        writeln!(f, "  Rules:")?;
        for rule in &self.rules {
            writeln!(f, "    {}", rule)?;
        }
        Ok(())
    }
}