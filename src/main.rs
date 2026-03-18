use waves::simulation::simulation::{Simulation, SimulationConfig};
use macroquad;

#[macroquad::main("Wave Simulation")]
async fn main() {
    let mut simulation = Simulation::new(SimulationConfig {
        grid_size: (300, 300),
        field_count: 3,
        rule_count: 6,
        dampening: 0.0,
        zero_tension: 0.1,
        elasticity: 1.0,
        time_step: 0.1,
        seed: None
    });

    loop {
        simulation.step();
        simulation.render().await;
    }
}
