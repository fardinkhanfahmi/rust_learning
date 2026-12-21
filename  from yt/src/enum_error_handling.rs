#[derive(Debug)]
enum option<emni,temni,emon,temon>{
   e(emni,emon),
   t(temni,temon),
}
fn ret(a:f64,b:f64)->option<String,f64,i32,f64>{
    if a==0.00 || b==0.00{
        option::e(String::from("one zero"),0)
    }
    else {
        option::t(7.00,6.00)
    }
}
pub fn run(){
    let a=ret(0.00,3.00);
    match &a{
        option::e(a,b)=>println!("{} {}",a,b),
        option::t(a,b)=>println!("{} {}",a,b),
    };
}