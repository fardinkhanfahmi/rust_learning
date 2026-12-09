#[derive(Debug)]
struct Rectangle{
    width:u32,
    height:u32,
}
impl Rectangle{
    fn area(&self)->u32{
    self.width*self.height
    }
    fn can_hold(&self,other:&Rectangle)->bool{
        self.width<=other.width &&self.height<=other.height
    }
}
pub fn run(){
    let rect1=Rectangle{
        width:12,
        height:20,
    };
    let rect2=Rectangle{
        width:22,
        height:30,
    };
    println!("The area of rect1 {:?}",rect1);
    println!("The area of rect2 {:?}",rect2);
    println!("The area of rect1 {}",rect1.area());
    println!("The area of rect2 {}",rect2.area());
    println!("rect2 can hold rect1 {} ",rect1.can_hold(&rect2));
}