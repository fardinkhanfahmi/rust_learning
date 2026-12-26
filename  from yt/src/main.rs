use auth_service::authenticate;
use auth_service::auth_utils::models::Credentials;
fn main() {
    let cred=Credentials{
        username:String::from("fardin"),
        password:String::from("1234"),
    };
    authenticate(cred);
}