#[derive(Debug)]
enum prac{
    t1(String,i32),
    t2(i32),
}
impl prac{
    fn square(&self)->i32{
     match self{
       prac::t2(w)=>w*w,
       _=>0,
     }
    }
}
pub fn run(){
    let in1=prac::t1(String::from("Hello"),5);
    let in2=prac::t2(6);
    match &in1{
        prac::t1(w,h)=>println!("{} {}",w,h),
        _=>println!("n"),
    }
    if let prac::t1(a,b)=&in1{
        println!("{} {}",a,b);
    } 
    println!("square of in2 is {}",in2.square());
}