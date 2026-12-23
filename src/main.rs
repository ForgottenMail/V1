use rand::{Rng, SeedableRng, rngs::SmallRng};
use vexide_embedded_graphics::DisplayDriver;
use vexide::prelude::*;
use vexide::smart::motor::BrakeMode;
use vexide::time::system_uptime;
use tinytga::Tga;
use std::time::Duration;
use std::rc::Rc;

use embedded_graphics::{
    pixelcolor::Rgb888,
    prelude::*,
    image::Image,
    primitives::Rectangle,
    pixelcolor::RgbColor,
};

/// 6-motor drivetrain robot with split arcade controls.


struct cascade_struct {
    motors: [Motor; 2],
    sensor: DistanceSensor,
    pid: PID,
    target_amount: f64,
    increment: f64,
    rotation: f64,
    pos:  f64,
    pos_motor: f64,
    max_height: f64,
    out: f64,
}

struct chainbar_struct  {
    motors: [Motor; 2],
    claw_sensor: DistanceSensor,
    claw: AdiDigitalOut,
    pid: PID,
    rotation: f64,
    target_rotation: f64,
    increment: f64,
    max_rotation: f64,
    pos: f64,
    out: f64,


}

struct drive_struct {
    left_motors: [Motor; 3],
    right_motors: [Motor; 3],
}
struct robot_struct {
    controller: Controller,
    display: DisplayDriver,
    Drivetrain:  drive_struct,
    Cascade: cascade_struct,
    Chainbar:  chainbar_struct,
}

pub struct PID {
    target: f64,
    kp: f64,
    ki: f64,
    kd: f64,

    integral: f64,
    previous_error: f64,
}

impl PID {
    pub fn new(kp: f64, ki: f64, kd: f64) ->  Self {
        Self {
            target: 0.0,
            kp,
            ki,
            kd,
            integral: 0.0,
            previous_error: 0.0,
        }
    }

    pub fn update(self: &mut Self, current: f64, target: f64) -> f64 {
        let error = target - current;

        let derivate = (error - self.previous_error) / 25.0;
        self.integral += error * 25.0;
        let p = self.kp * error;
        let i = self.ki * self.integral;
        let d = self.kd * derivate;

        self.previous_error = error;

        let out: f64 = p + i + d;
        out

    }
}


impl robot_struct {
    async fn go_to_home(&mut self) {
        let Chainbar = Rc::clone(&self.Chainbar);
        let Cascade = Rc::clone(&self.Cascade);


        vexide::task::spawn(async move {
            while chainbar.pos() > 0.5 {

            }            
            sleep(Duration::from_millis(500)).await;

        })
        .detach();
    }

    async fn random_image(&mut self) {
        let seed = system_uptime().as_nanos();

        let mut rng = SmallRng::seed_from_u64(seed.try_into().unwrap());

        let roll = rng.random_range(1..=6);

        match roll {
            1 => {
                let tga: Tga<Rgb888> = Tga::from_slice(include_bytes!("../assets/Nameless.tga")).unwrap();

                let image = Image::new(&tga, Point {x:120, y: 0});
                let screen_area = Rectangle::new(Point::zero(), Size::new(479, 239));
                self.display.clear(Rgb888::BLACK).unwrap();

                image.draw(&mut self.display.clipped(&screen_area)).unwrap();
            }
            2 => {
                let tga: Tga<Rgb888> = Tga::from_slice(include_bytes!("../assets/BeAFemboy.tga")).unwrap();

                let image = Image::new(&tga, Point {x:120, y: 0});
                let screen_area = Rectangle::new(Point::zero(), Size::new(479, 239));
                self.display.clear(Rgb888::BLACK).unwrap();

                image.draw(&mut self.display.clipped(&screen_area)).unwrap();

            }

            3 => {
                let tga: Tga<Rgb888> = Tga::from_slice(include_bytes!("../assets/yes.tga")).unwrap();

                let image = Image::new(&tga, Point {x:120, y: 0});
                let screen_area = Rectangle::new(Point::zero(), Size::new(479, 239));
                self.display.clear(Rgb888::BLACK).unwrap();

                image.draw(&mut self.display.clipped(&screen_area)).unwrap();

            }

            4 => {
                let tga: Tga<Rgb888> = Tga::from_slice(include_bytes!("../assets/TomboyMilk.tga")).unwrap();

                let image = Image::new(&tga, Point {x:120, y: 0});
                let screen_area = Rectangle::new(Point::zero(), Size::new(479, 239));
                self.display.clear(Rgb888::BLACK).unwrap();

                image.draw(&mut self.display.clipped(&screen_area)).unwrap();

            }

            5 => {
                let tga: Tga<Rgb888> = Tga::from_slice(include_bytes!("../assets/5GTowers.tga")).unwrap();

                let image = Image::new(&tga, Point {x:120, y: 0});
                let screen_area = Rectangle::new(Point::zero(), Size::new(479, 239));
                self.display.clear(Rgb888::BLACK).unwrap();

                image.draw(&mut self.display.clipped(&screen_area)).unwrap();

            }

            6 => {
                let tga: Tga<Rgb888> = Tga::from_slice(include_bytes!("../assets/Wowee.tga")).unwrap();

                let image = Image::new(&tga, Point {x:120, y: 0});
                let screen_area = Rectangle::new(Point::zero(), Size::new(479, 239));
                self.display.clear(Rgb888::BLACK).unwrap();

                image.draw(&mut self.display.clipped(&screen_area)).unwrap();
            }

            _ => println!("Fallback"),

            
        }

    }

}

impl Compete for robot_struct {
    async fn driver(&mut self) {

        for motor in self.Drivetrain.left_motors.iter_mut(){
            _ = motor.brake(BrakeMode::Hold).ok();
        }
        for motor in self.Drivetrain.right_motors.iter_mut(){
            _ = motor.brake(BrakeMode::Hold).ok();
        }
        for motor in self.Cascade.motors.iter_mut(){
            _ = motor.brake(BrakeMode::Hold).ok();
        }
        for motor in self.Chainbar.motors.iter_mut(){
            _ = motor.brake(BrakeMode::Hold).ok();
        }

        
        let winch_radius: f64 = 0.125;

        let pin_score_positions: Vec<f64> = vec![0.5, 3.0, 5.5, 8.0];

        let mut pin_index: usize = 0;


        loop {
            // let style = MonoTextStyle::new(&FONT_6X10, Rgb888::GREEN);
            //
            // Text::new("Hello,\nRust!", Point::new(2, 28), style)
            //     .draw(&mut self.isplay)
            //     .unwrap();
            //
           
            let controller_state = self.controller.state().unwrap_or_default();


            // - Right stick's vertical motion dictates the robot's forward voltage.
            // - Left stick's sideways motion dictates the robot's turning voltage.
            let left_forward = controller_state.left_stick.y();
            let right_forward = controller_state.right_stick.y();

            if let Ok(angle) = self.Cascade.motors[0].position() {
                self.Cascade.rotation = angle.as_radians();
            }
            if let Ok(angle) = self.Cascade.motors[1].position() {
                self.Cascade.rotation += angle.as_radians();
            } 

            if let Ok(angle) = self.Chainbar.motors[0].position() {
                self.Chainbar.rotation = angle.as_radians();
            }
            if let Ok(angle) = self.Chainbar.motors[1].position() {
                self.Chainbar.rotation += angle.as_radians();
            } 

            self.Chainbar.rotation = self.Chainbar.rotation / 2.0;


            self.Cascade.rotation = self.Cascade.rotation / 2.0;

            self.Cascade.pos_motor = self.Cascade.rotation * winch_radius * 3.0;

            // if let Ok(Some(object)) = self.Cascade.sensor.object() {
            //     if self.Cascade.pos_motor < 1.5 {
            //         self.Cascade.pos = object.distance.into();
            //         println!("object distance: {}", object.distance);
            //     }
                // else {
            self.Cascade.pos = self.Cascade.pos_motor;
            //     }
            // } 

            // Move left motors.
            if controller_state.button_l1.is_pressed() {
                if self.Chainbar.target_rotation <= 0.0 {
                    self.Chainbar.target_rotation += self.Chainbar.increment;
                }
                self.Chainbar.out = self.Chainbar.pid.update(self.Chainbar.rotation, self.Chainbar.target_rotation).clamp(-12.0, 12.0);
                for motor in self.Chainbar.motors.iter_mut() {
                    _ = motor.set_voltage(self.Chainbar.out);
                }
             } else if controller_state.button_l2.is_pressed() {
                if self.Chainbar.target_rotation >= self.Chainbar.max_rotation {
                    self.Chainbar.target_rotation -= self.Chainbar.increment;
                }
                self.Chainbar.out = self.Chainbar.pid.update(self.Chainbar.rotation, self.Chainbar.target_rotation).clamp(-12.0, 12.0);
                for motor in self.Chainbar.motors.iter_mut() {
                    _ = motor.set_voltage(self.Chainbar.out);
                }
            
             } else {
                self.Chainbar.out = self.Chainbar.pid.update(self.Chainbar.rotation, self.Chainbar.target_rotation).clamp(-12.0, 12.0);
                for motor in self.Chainbar.motors.iter_mut() {
                    _ = motor.set_voltage(self.Chainbar.out);
                }
            }

            if controller_state.button_r1.is_pressed() {
                if self.Cascade.target_amount <= self.Cascade.max_height {
                    self.Cascade.target_amount += self.Cascade.increment;
                }
                self.Cascade.out = self.Cascade.pid.update(self.Cascade.pos, self.Cascade.target_amount).clamp(-12.0, 12.0);
                for motor in self.Cascade.motors.iter_mut() {
                    _ = motor.set_voltage(self.Cascade.out);
                }
            } else if controller_state.button_r2.is_pressed() {
                if self.Cascade.target_amount >= 0.0 {
                    self.Cascade.target_amount -= self.Cascade.increment;
                }
                self.Cascade.out = self.Cascade.pid.update(self.Cascade.pos, self.Cascade.target_amount).clamp(-12.0, 12.0);
                for motor in self.Cascade.motors.iter_mut() {
                    _ = motor.set_voltage(self.Cascade.out);
                }
            } else {
                self.Cascade.out = self.Cascade.pid.update(self.Cascade.pos, self.Cascade.target_amount).clamp(-12.0, 12.0);
                for motor in self.Cascade.motors.iter_mut() {
                    _ = motor.set_voltage(self.Cascade.out);
                }
            }

            for motor in self.Drivetrain.left_motors.iter_mut() {
                _ = motor.set_voltage((left_forward) * Motor::V5_MAX_VOLTAGE);
            }

            // Move right motors.
            for motor in self.Drivetrain.right_motors.iter_mut() {
                _ = motor.set_voltage((right_forward) * Motor::V5_MAX_VOLTAGE);
            }

            if controller_state.button_b.is_now_pressed() {
                _ = self.Chainbar.claw.toggle();
            }
            if let Ok(Some(object)) = self.Chainbar.claw_sensor.object() {
                if object.distance < 37 && self.Cascade.pos < 0.5 && self.Chainbar.claw.is_high().unwrap_or(true) {
                    _ = self.Chainbar.claw.toggle();
                }
            } 

            if controller_state.button_y.is_now_pressed() {
                if pin_index < pin_score_positions.len() {
                    pin_index += 1;
                }
                self.Cascade.target_amount = pin_score_positions[pin_index];
            } else if controller_state.button_right.is_now_pressed() {
                if pin_index > 0 {
                    pin_index -= 1;
                }
               self.Cascade.target_amount = pin_score_positions[pin_index];
            }
            if controller_state.button_down.is_now_pressed() {
                self.Cascade.target_amount = 0.0;
                self.Chainbar.target_rotation = 0.0;
            }

            



            sleep(Controller::UPDATE_INTERVAL).await;

            
        }
    }
}


#[vexide::main]
async fn main(peripherals: Peripherals) {
    
    let expander = AdiExpander::new(peripherals.port_4);

    let Drivetrain = drive_struct {

            left_motors: [
                Motor::new(peripherals.port_1, Gearset::Blue, Direction::Reverse),
                Motor::new(peripherals.port_2, Gearset::Blue, Direction::Reverse),
                Motor::new(peripherals.port_20, Gearset::Blue, Direction::Reverse),
            ],
            right_motors: [
                Motor::new(peripherals.port_5, Gearset::Blue, Direction::Forward),
                Motor::new(peripherals.port_12, Gearset::Blue, Direction::Forward),
                Motor::new(peripherals.port_10, Gearset::Blue, Direction::Forward),
            ],

    };


   let Cascade =  cascade_struct {
            motors: [
                Motor::new(peripherals.port_19, Gearset::Blue, Direction::Forward),
                Motor::new(peripherals.port_9, Gearset::Blue, Direction::Reverse),
            ],

            sensor: DistanceSensor::new(peripherals.port_3),

            pid: PID {
                target: 0.0,
                kp: 3.0,
                ki: 0.0,
                kd: 5.0,

                integral: 0.0,
                previous_error: 0.0,
        },

            target_amount:  0.0,

            increment:  0.775,

            rotation:  0.0,

            pos:  0.0,

            pos_motor:  0.0,

            max_height: 17.0,

            out: 0.0, 





   };

    let Chainbar = chainbar_struct {
            motors: [
                Motor::new_exp(peripherals.port_17, Direction::Forward),
                Motor::new_exp(peripherals.port_8, Direction::Reverse),
            ],

            claw_sensor: DistanceSensor::new(peripherals.port_15),

            claw: AdiDigitalOut::new(expander.adi_a),

            pid: PID {
                target: 0.0,
                kp: 2.0,
                ki: 0.0,
                kd: 90.0,

                integral: 0.0,
                previous_error: 0.0,

            },

            rotation: 0.0,

            target_rotation:  0.0,

            increment:  0.4,

            max_rotation:  -17.4,

            pos: 0.0,

            out: 0.0,

    };

    let mut self_robot = robot_struct {
            controller: peripherals.primary_controller,
            display: DisplayDriver::new(peripherals.display),

            Drivetrain: Drivetrain,
            Cascade: Cascade,
            Chainbar: Chainbar,
        
    };
    self_robot.random_image();
    self_robot.compete().await;
}


