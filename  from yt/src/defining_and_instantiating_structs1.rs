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
  let area=calculate_area(rect);
  println!("The area {area}");
}
fn calculate_area(rect:Rectangle)->u32
{
   rect.width*rect.height
}