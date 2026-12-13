enum Day{
    Saturday,
    Sunday,
    Monday,
}
pub fn run(){
    let today = Day::Saturday;
    match today {
        Day::Sunday=>println!("Holiday"),
        _=>println!("Working Day"),
    }
}