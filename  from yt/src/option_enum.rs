#[derive(Debug)]
enum Option<T> {
    Some(T),
    None,
}
pub fn run() {

    let x: Option<i32> = Some(100);

    let y: Option<i32> = None;

    println!("{:?}", x);

    println!("{:?}", y);
}