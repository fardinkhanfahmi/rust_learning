#[derive(Debug)]

enum Day {
    Saturday,
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
}

pub fn run() {
    let today = Day::Sunday;

    println!("{:?}", today);
}