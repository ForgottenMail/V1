use rand::{Rng, SeedableRng, rngs::SmallRng};
use vexide_embedded_graphics::DisplayDriver;
use vexide::prelude::*;
use vexide::smart::motor::BrakeMode;
use vexide::time::system_uptime;
use vexide::math::Angle;
use tinytga::Tga;

use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::Rgb888,
    prelude::*,
    text::Text,
    image::Image,
    primitives::Rectangle,
    pixelcolor::RgbColor,
};

/// 6-motor drivetrain robot with split arcade controls.
struct Robot {
    controller: Controller,
    left_motors: [Motor; 3],
    right_motors: [Motor; 3],
    cascade_motors: [Motor; 2],
    chainbar_motors: [Motor; 2],
    claw: AdiDigitalOut,
    cascade_sensor: DistanceSensor,
    claw_sensor: DistanceSensor,
    display: DisplayDriver,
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




impl Robot {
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

impl Compete for Robot {
    async fn driver(&mut self) {



        let mut cascade_pid = PID {
            target: 0.0,
            kp: 3.0,
            ki: 0.03,
            kd: 5.0,

            integral: 0.0,
            previous_error: 0.0,
        };

        let mut chainbar_pid = PID {
            target: 0.0,
            kp: 3.0,
            ki: 0.0,
            kd: 0.0,

            integral: 0.0,
            previous_error: 0.0,

        };

        for motor in self.left_motors.iter_mut(){
            _ = motor.brake(BrakeMode::Hold).ok();
        }
        for motor in self.right_motors.iter_mut(){
            _ = motor.brake(BrakeMode::Hold).ok();
        }
        for motor in self.cascade_motors.iter_mut(){
            _ = motor.brake(BrakeMode::Hold).ok();
        }
        for motor in self.chainbar_motors.iter_mut(){
            _ = motor.brake(BrakeMode::Hold).ok();
        }

        let mut cascade_target_amount: f64 = 0.0;

        let cascade_loop_increment: f64 = 0.775;

        let winch_radius: f64 = 0.125;

        let mut cascade_rotation: f64 = 0.0;
        
        let mut cascade_pos: f64 = 0.0;

        let mut cascade_pos_motor: f64 = 0.0;
        
        let max_height = 17.0;

        let mut chainbar_rotation: f64 = 0.0;
        
        let mut chainbar_target_rotation: f64 = 0.0;

        let chainbar_increment: f64 = 3.0;
        
        let max_chainbar_rotation: f64 = 960;


        loop {

            // let style = MonoTextStyle::new(&FONT_6X10, Rgb888::GREEN);
            //
            // Text::new("Hello,\nRust!", Point::new(2, 28), style)
            //     .draw(&mut self.display)
            //     .unwrap();
            //
            let controller_state = self.controller.state().unwrap_or_default();


            // - Right stick's vertical motion dictates the robot's forward voltage.
            // - Left stick's sideways motion dictates the robot's turning voltage.
            let left_forward = controller_state.left_stick.y();
            let right_forward = controller_state.right_stick.y();

            if let Ok(angle) = self.cascade_motors[0].position() {
                cascade_rotation = angle.as_radians();
            }
            if let Ok(angle) = self.cascade_motors[1].position() {
                cascade_rotation += angle.as_radians();
            } 

            if let Ok(angle) = self.chainbar_motors[0].position() {
                chainbar_rotation = angle.as_radians();
            }
            if let Ok(angle) = self.chainbar_motors[1].position() {
                chainbar_rotation += angle.as_radians();
            } 

            chainbar_rotation = chainbar_rotation / 2.0;


            cascade_rotation = cascade_rotation / 2.0;

            let cascade_pos_motor = cascade_rotation * winch_radius * 3.0;

            // if let Ok(Some(object)) = self.cascade_sensor.object() {
            //     if cascade_pos_motor < 1.5 {
            //         cascade_pos = object.distance.into();
            //         println!("object distance: {}", object.distance);
            //     }
                // else {
            cascade_pos = cascade_pos_motor;
            //     }
            // } 

            // Move left motors.
            if controller_state.button_l1.is_pressed() {
                if chainbar_target_rotation <= max_chainbar_rotation {
                    chainbar_target_rotation += chainbar_increment;
                }
                let out = chainbar_pid.update(cascade_pos, cascade_target_amount).clamp(-12.0, 12.0);
                for motor in self.chainbar_motors.iter_mut() {
                    _ = motor.set_voltage(out);
                }
            }
             } else if controller_state.button_l2.is_pressed() {
                if chainbar_target_rotation >= 0.0 {
                    chainbar_target_rotation -= chainbar_increment;
                }
                let out = chainbar_pid.update(cascade_pos, cascade_target_amount).clamp(-12.0, 12.0);
                for motor in self.chainbar_motors.iter_mut() {
                    _ = motor.set_voltage(out);
                }
            
             } else {
                let out = chainbar_pid.update(cascade_pos, cascade_target_amount).clamp(-12.0, 12.0);
                for motor in self.chainbar_motors.iter_mut() {
                    _ = motor.set_voltage(out);
                    }
            }

            if controller_state.button_r1.is_pressed() {
                if cascade_target_amount <= max_height {
                    cascade_target_amount += cascade_loop_increment;
                }
                let mut out = cascade_pid.update(cascade_pos, cascade_target_amount).clamp(-12.0, 12.0);
                for motor in self.cascade_motors.iter_mut() {
                    _ = motor.set_voltage(out);
                }
            
            } else if controller_state.button_r2.is_pressed() {
                if cascade_target_amount >= 0.0 {
                    cascade_target_amount -= cascade_loop_increment;
                }
                let mut out = cascade_pid.update(cascade_pos, cascade_target_amount).clamp(-12.0, 12.0);
                for motor in self.cascade_motors.iter_mut() {
                    _ = motor.set_voltage(out);
                }
            } else {
                let mut out = cascade_pid.update(cascade_pos, cascade_target_amount).clamp(-12.0, 12.0);
                for motor in self.cascade_motors.iter_mut() {
                    _ = motor.set_voltage(out);
                }
            }


            for motor in self.left_motors.iter_mut() {
                _ = motor.set_voltage((left_forward) * Motor::V5_MAX_VOLTAGE);
            }

            // Move right motors.
            for motor in self.right_motors.iter_mut() {
                _ = motor.set_voltage((right_forward) * Motor::V5_MAX_VOLTAGE);
            }

            if controller_state.button_b.is_now_pressed() {
                _ = self.claw.toggle();
            }
            if let Ok(Some(object)) = self.claw_sensor.object() {
                if object.distance < 37 && cascade_pos < 0.5 && self.claw.is_high().unwrap_or(true) {
                    _ = self.claw.toggle();
                }
            } 


            sleep(Controller::UPDATE_INTERVAL).await;

            
        }
    }
}


#[vexide::main]
async fn main(peripherals: Peripherals) {
    
    let expander = AdiExpander::new(peripherals.port_4);
    let mut self_robot = Robot {
            controller: peripherals.primary_controller,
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
            cascade_motors: [
                Motor::new(peripherals.port_19, Gearset::Blue, Direction::Forward),
                Motor::new(peripherals.port_9, Gearset::Blue, Direction::Reverse),
            ],
            chainbar_motors: [
                Motor::new_exp(peripherals.port_17, Direction::Forward),
                Motor::new_exp(peripherals.port_8, Direction::Reverse),
            ],


            claw: AdiDigitalOut::new(expander.adi_a),

            cascade_sensor: DistanceSensor::new(peripherals.port_3),
            claw_sensor: DistanceSensor::new(peripherals.port_15),
            display: DisplayDriver::new(peripherals.display),
        
    };
    self_robot.random_image();
    self_robot.compete().await;
}


