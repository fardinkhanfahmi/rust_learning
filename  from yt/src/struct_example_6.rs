use std::io;
struct color(u8,u8,u8);
struct point(u8,u8,u8);
pub fn run()
{
    let red =color (100,0,0);
    set_bg_color(red);
    let poin=point(30,40,90);
    move_point(poin);
}
fn set_bg_color(Color:color)
{
    println!("{},{},{}",Color.0,Color.1,Color.2);
}
fn move_point(poin:point)
{
    println!("{},{},{}",poin.0,poin.1,poin.2);
}