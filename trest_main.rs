#[cfg(test)]
mod tests {
    use super::*;
    use fake::{
        Fake,
        faker::{
            internet::en::SafeEmail,
            name::en::Name,
            phone_number::en::PhoneNumber,
        },
        locales::EN,
    };
    use rand::Rng;

    #[test]
    fn test_create_user() {
        for _ in 0..10 {
            let username: String = Name(EN).fake();
            let email: String = SafeEmail(EN).fake();
            let phone: String = PhoneNumber(EN).fake();
            let password = format!("Pass{}", rand::thread_rng().gen::<u32>());

            let user = User::new(&username, &email, &phone, &password);

            assert_eq!(user.username, username.to_lowercase());
            assert_eq!(user.email, email.to_lowercase());
            assert_eq!(user.phone_number, phone.to_lowercase());
            assert!(user.verify_password(&password));
        }
    }
}
