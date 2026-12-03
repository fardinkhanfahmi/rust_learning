struct Rectangle{
    width:u32,
    height:u32,
}
pub fn run()
{
  let rect=Rectangle{
    width:32,
    height:50,
  };
  let area=calculate_area(&rect);
  println!("The area of the rectangle is {area} and width is {}",rect.width);
}
fn calculate_area(rect:&Rectangle)->u32
{
   rect.width*rect.height
}