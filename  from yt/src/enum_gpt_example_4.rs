#[derive(Debug)]
enum shape{
    circle(f64),
    rectangle(f64,f64),
}
impl shape{
    fn area(&self)->f64{
        match self{
            shape::circle(a)=>3.141594*a*a,
            shape::rectangle(a,b)=>b*a,
        }
    }
}
pub fn run(){
    let in1=shape::circle(3.0);
    let in2=shape::rectangle(3.0,4.0);
    println!("Area of in1 is {}",in1.area());
    println!("Area of in2 is {}",in2.area());
}