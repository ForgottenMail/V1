use vexide::*;
use vexide::peripherals::Peripherals;
use vexide::competition::Compete;
use vexide::prelude::CompeteExt;

struct MyRobot {}
impl Compete for MyRobot {
    async fn disabled(&mut self) {
        println!("Robot is disabled.");
    }
    async fn autonomous(&mut self) {
        println!("Running in autonomous mode!");
    }
    async fn driver(&mut self) {
        println!("Running in driver mode!");
    }
}
#[vexide::main]
async fn main(_peripherals: Peripherals) {
    let my_robot = MyRobot {};
    my_robot.compete().await;
}
