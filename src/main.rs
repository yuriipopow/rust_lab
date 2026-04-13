use std::hash::RandomState;
use rand::{random, random_range, Rng};
use crate::DeviceState::Connected;

enum DeviceState {
    Disconnected,
    Connecting,
    Connected{signal:i32}
}

fn main() {
    let state: DeviceState = DeviceState::Connected {signal:30};

    match state {
        DeviceState::Disconnected => println!("Disconnected"),
        DeviceState::Connecting => println!("Connecting"),
        DeviceState::Connected {signal} => println!("Connected with signal {}", signal)
    }
    for i in 0..10 {
    let result: Result<i32,String> = read_sensor_value(1);
    match result {
        Ok(value) => println!("Sensor value: {}", value),
        Err(error) => println!("Error reading sensor: {}", error)
    }}

    let result_of_created_loop = create_loop(10);
    match result_of_created_loop {
        Ok(()) => {
            println!("Loop created successfully");
        }
        Err(value) => {
            println!("Error creating loop: {}", value);
        }
    }
}

fn read_sensor_value(sensor_pin:i32) -> Result<i32,String>{
    let rand_int = random::<i32>();
    match rand_int {
        0..=100 => Ok(rand_int),
        _ => Err("Sensor error".to_string())
    }


}


fn create_loop(iterations: i32) -> Result<(),String>{
    for i in 0..iterations {
        println!("Iteration {}", i);
    }
    Err("Error creating loop".to_string())
}