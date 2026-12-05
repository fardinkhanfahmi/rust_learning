#[derive(Debug)]
struct Rectangle{
    width:u32,
    height:u32,
}
pub fn run()
{
    let rect=Rectangle{
        width:32,
        height:60,
    };
    let area=dbg!(calculate_area(&rect));
    dbg!(&rect);
    println!("The area is {:#?} is {area}",rect);
}
fn calculate_area(Rect:&Rectangle)->u32{
    Rect.width*Rect.height
}