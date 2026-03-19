use waves::simulation::simulation::{Simulation, SimulationConfig};
use macroquad;

#[macroquad::main("Wave Simulation")]
async fn main() {
    let mut simulation = Simulation::new(SimulationConfig {
        grid_size: (300, 300),
        field_count: 3,
        rule_count: 6,
        dampening: 0.0,
        zero_tension: 0.0,
        elasticity: 1.0,
        time_step: 0.1,
        seed: Some([140, 253, 194, 160, 212, 177, 62, 165, 251, 157, 109, 132, 112, 59, 176, 132, 67, 33, 228, 250, 226, 151, 190, 49, 59, 156, 249, 219, 213, 246, 69, 162])
    });
    println!("Simulation: {}", simulation);

    loop {
        simulation.step();
        simulation.handle_events().await;
        simulation.render().await;
    }
}
