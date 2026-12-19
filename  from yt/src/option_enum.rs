#[derive(Debug)]
enum option<T>{
    Some(T),
    None,
}
pub fn run(){
    let x:option<i32> = option::Some(90);
    let y:option<String> = option::Some(String::from("String"));
    println!("{:?} {:?}",x,y);
    match &y{
        option::Some(x)=>println!("{}",x),
        option::None=>println!("Nothing"),
    };
}