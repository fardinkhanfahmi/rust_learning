enum text{
  tuple1(String,u32),
  tuple2(u32),
}
pub fn run(){
    let in1=text::tuple1(String::from("Hello"),20);
    let in3=text::tuple2(20);
    let in2=text::tuple1(String::from("Hell"),2);
    let in4=text::tuple2(2);
    if let text::tuple1(a,b)=&in1 && let text::tuple1(c,d)=&in2{
    println!("{}",b-d);
    }
}