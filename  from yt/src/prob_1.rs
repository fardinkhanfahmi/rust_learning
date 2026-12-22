enum TrafficLight{
    Red(String),
    Green(String),
    Yellow(String),
}
pub fn run(){
    let x=TrafficLight::Red(String::from("Stop"));
    let y=TrafficLight::Green(String::from("Go"));
    let z=TrafficLight::Yellow(String::from("Wait"));
    if let TrafficLight::Red(x)=&x && let TrafficLight::Green(y)=&y && let TrafficLight::Yellow(z)=&z{
        println!("Red:{}",x);
        println!("Green:{}",y);
        println!("Yellow:{}",z);
    }
}