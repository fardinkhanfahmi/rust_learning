use std::io;
#[derive(Debug)]
struct Rectangle{
    width : u32,
    height : u32,
}
impl Rectangle
{
   fn calculate_area(&self)->u32
   {
      self.width*self.height
   }
}
pub fn run()
{
   let rect=Rectangle{
    width:32,
    height:60,
   };
   println!("The area of the rectangle is {:?} and {}",rect,rect.calculate_area());
}