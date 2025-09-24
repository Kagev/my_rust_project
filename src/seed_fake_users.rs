use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use fake::{Fake, faker::internet::en::SafeEmail, faker::name::en::Name, faker::phone_number::en::PhoneNumber};

pub async fn seed_fake_users(pool: &PgPool) -> Result<(), sqlx::Error> {
    for _ in 0..25 {
        let id = Uuid::new_v4();
        let username: String = Name().fake();
        let email: String = SafeEmail().fake();
        let phone_number: String = PhoneNumber().fake();
        let password_hash: String = format!("hash_{}", Uuid::new_v4()); // умовно
        let created_at = Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO users (id, username, email, phone_number, password_hash, created_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
            id,
            username,
            email,
            phone_number,
            password_hash,
            created_at
        )
            .execute(pool)
            .await?;
    }

    println!("Inserted 10 fake users (faker crate)!");
    Ok(())
}
