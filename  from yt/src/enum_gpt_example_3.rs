enum Text{
    St(String),
    Number(i32,String),
}
pub fn run()
{
    let input2=Text::St(String::from("Enum learning"));
    let input1=Text::Number(4,String::from("Enum learning"));
    match input1{
        Text::St(s)=>println!("{}",s),
        _=>println!("Nothing"),
    }
    match input2{
        Text::Number(s,t)=>println!("{},{}",s,t),
        _=>println!("Nothing"),
    }
}