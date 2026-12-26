#![allow(dead_code, unused_variables)]
mod database{
    pub enum Status{
    CONNECTED,
    INTERRUPTED,
}
    pub fn connect_to_database()->Status{
   Status::CONNECTED
}
    pub fn get_user(){

}
}
pub mod auth_utils{
    pub fn login(cred:models::Credentials){
 crate::database::get_user()
}
pub mod models{
    pub struct Credentials{
   pub username:String,
   pub password:String,
}
}
}
pub fn authenticate(cred:auth_utils::models:: Credentials){
if let database::Status::CONNECTED=database::connect_to_database(){
   auth_utils::login(cred);//
}
}