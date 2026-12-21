use std::array;

enum option<T,E>{
    some(T),
    none(E),
}
fn tar(b:&[i32],target:i32)->option<usize,String>{
  let mut i:usize=0;
  while i<b.len(){
       if b[i]==target{return option::some(i);}
       i+=1;
  }
  option::none(String::from("Not found"))
}
pub fn run(){
    let a=[1,2,3,4];
    let x=tar(&a,4);
    match &x{
        option::some(w)=>println!("{}",w),
        option::none(w)=>println!("{}",w),
    }
}