//! Головний модуль - точка входу у програму
mod db;
mod menu;
mod db_coonnection;

use std::io;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::SaltString;
use rand::random;
use uuid::Uuid;
use sqlx::FromRow;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use regex::Regex;
use anyhow::{Result, Context};

/// Структура User
#[derive(Debug, Serialize, Deserialize, FromRow)]
struct User {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub phone_number: String,
    pub password_hash: String,
    pub salt: String,
    pub created_at: DateTime<Utc>,
}

impl User {
    /// Створення нового User
    pub fn new(username: &str, email: &str, phone_number: &str, password: &str) -> Self {
        let salt_bytes: [u8; 16] = random::<[u8; 16]>();
        let salt = SaltString::encode_b64(&salt_bytes).expect("Error salt coding");

        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .expect("Error hashing password")
            .to_string();

        User {
            id: Uuid::new_v4(),
            username: username.to_string(),
            email: email.to_string(),
            phone_number: phone_number.to_string(),
            password_hash,
            salt: salt.to_string(),
            created_at: Utc::now(),
        }
    }

    /// Перевірка паролю User
    fn verify_password(&self, password: &str) -> bool {
        let parsed_hash = PasswordHash::new(&self.password_hash)
            .expect("The wrong format of Hash");
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok()
    }

    /// Функція для структурного виводу інформації о User
    fn display(&self) {
        println!(
            "ID: {}, Username: {}, Email: {}, Phone: {}, Created at: {}",
            self.id, self.username, self.email, self.phone_number, self.created_at
        );
    }

    /// Валідація email
    pub fn validate_email(email: &str) -> bool {
        let re = Regex::new(r"^[\w.-]+@([\w-]+\.)+[a-zA-Z]{2,}$").unwrap();
        re.is_match(email)
    }

    /// Валідація номеру телефона
    pub fn validate_phone(phone: &str) -> bool {
        let re = Regex::new(r"^\+380\s?\d{2}\s?\d{3}\s?\d{2}\s?\d{2}$").unwrap();
        re.is_match(phone)
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let db_user = db::Database::new()
        .await
        .context("Не вдалося ініціалізувати базу даних")?;


    menu::Menu::print_menu();

    let mut input_username = String::new();
    let mut input_email = String::new();
    let mut input_phone = String::new();

    loop {
        let mut input_choice = String::new();
        io::stdin()
            .read_line(&mut input_choice)
            .context("Помилка зчитування вибору")?;

        if input_choice.trim().eq_ignore_ascii_case("exit") {
            break;
        }

        match menu::Menu::from_input_menu(&input_choice) {
            menu::Menu::AddUser => {
                println!("ADD NEW USER");

                let username = loop {
                    input_username.clear();
                    println!("Enter your username: ");
                    io::stdin()
                        .read_line(&mut input_username)
                        .context("Failed to read username")?;
                    let name = input_username.trim().to_lowercase();

                    if db_user.search_username(&name).await?.is_some() {
                        println!("Such a user exists, try another one!");
                    } else if name.is_empty() {
                        println!("Username cannot be empty!");
                    } else {
                        break name;
                    }
                };

                let email = loop {
                    input_email.clear();
                    println!("Enter your email: ");
                    io::stdin()
                        .read_line(&mut input_email)
                        .context("Failed to read email")?;
                    let email = input_email.trim().to_lowercase();

                    if db_user.search_email(&email).await?.is_some() {
                        println!("Such email exists, try another one!");
                    } else if email.is_empty() {
                        println!("Email cannot be empty!");
                    } else if !User::validate_email(&email) {
                        println!("Invalid email format! Valid format: example@mail.com");
                    } else {
                        break email;
                    }
                };

                let phone_number = loop {
                    input_phone.clear();
                    println!("Enter your phone number: ");
                    io::stdin()
                        .read_line(&mut input_phone)
                        .context("Failed to read phone number")?;
                    let phone = input_phone.trim().to_lowercase();

                    if db_user.search_phone(&phone).await?.is_some() {
                        println!("Such phone exists, try another one!");
                    } else if phone.is_empty() {
                        println!("Phone number cannot be empty!");
                    } else if !User::validate_phone(&phone) {
                        println!("Phone number is not valid for Ukraine. Format: +380 xx xxx xx xx");
                    } else {
                        break phone;
                    }
                };

                let password = loop {
                    let mut input_pass1 = String::new();
                    let mut input_pass2 = String::new();

                    println!("Enter password: ");
                    io::stdin()
                        .read_line(&mut input_pass1)
                        .context("Failed to read password")?;
                    println!("Confirm password: ");
                    io::stdin()
                        .read_line(&mut input_pass2)
                        .context("Failed to read password confirmation")?;

                    let pass1 = input_pass1.trim().to_string();
                    let pass2 = input_pass2.trim().to_string();

                    if pass1.is_empty() || pass2.is_empty() {
                        println!("Password cannot be empty!");
                    } else if pass1 != pass2 {
                        println!("Passwords do not match, try again!");
                    } else {
                        break pass1;
                    }
                };

                let user = User::new(&username, &email, &phone_number, &password);
                db_user.add_user(user).await
                    .context("Failed to add user")?;
                println!("User successfully added!");
            }
            menu::Menu::ShowAllUsers => {
                println!("SHOW ALL USERS");
                if db_user.is_empty().await? {
                    println!("Database is empty");
                } else {
                    let users = db_user.show_all_users().await?;
                    for user in users {
                        user.display();
                    }
                }
            }
            menu::Menu::Search => {
                loop {
                    menu::MenuSearch::print_menu_search();
                    let mut sub_choice = String::new();
                    io::stdin()
                        .read_line(&mut sub_choice)
                        .context("Failed to read search choice")?;

                    if sub_choice.trim().eq_ignore_ascii_case("exit") {
                        break;
                    }

                    match menu::MenuSearch::from_input_menu_search(&sub_choice) {
                        menu::MenuSearch::UserSearch => {
                            println!("Enter username: ");
                            let mut input_search = String::new();
                            io::stdin()
                                .read_line(&mut input_search)
                                .context("Failed to read search input")?;
                            let search = input_search.trim().to_lowercase();

                            if let Some(user) = db_user.search_username(&search).await? {
                                user.display();
                            } else {
                                println!("User not found!");
                            }
                        }
                        menu::MenuSearch::EmailSearch => {
                            println!("Enter email: ");
                            let mut input_search = String::new();
                            io::stdin()
                                .read_line(&mut input_search)
                                .context("Failed to read search input")?;
                            let search = input_search.trim().to_lowercase();

                            if let Some(user) = db_user.search_email(&search).await? {
                                user.display();
                            } else {
                                println!("User not found!");
                            }
                        }
                        menu::MenuSearch::PhoneSearch => {
                            println!("Enter phone number: ");
                            let mut input_search = String::new();
                            io::stdin()
                                .read_line(&mut input_search)
                                .context("Failed to read search input")?;
                            let search = input_search.trim().to_lowercase();

                            if let Some(user) = db_user.search_phone(&search).await? {
                                user.display();
                            } else {
                                println!("User not found!");
                            }
                        }
                        menu::MenuSearch::Return => break,
                        menu::MenuSearch::SearchUnknown => println!("Unknown search option!"),
                    }
                }
            }
            menu::Menu::SignIn => {
                println!("SIGN IN");
                let input_login = {
                    let mut input = String::new();
                    println!("Enter your login (username, email, or phone): ");
                    io::stdin()
                        .read_line(&mut input)
                        .context("Failed to read login")?;
                    input.trim().to_lowercase()
                };

                let user_opt = async {
                    if let Some(user) = db_user.search_username(&input_login).await.context("Failed to search by username")? {
                        return Ok(Some(user));
                    }
                    if let Some(user) = db_user.search_email(&input_login).await.context("Failed to search by email")? {
                        return Ok(Some(user));
                    }
                    if let Some(user) = db_user.search_phone(&input_login).await.context("Failed to search by phone")? {
                        return Ok(Some(user));
                    }
                    Ok::<Option<User>, anyhow::Error>(None)
                }.await?;

                if let Some(user) = user_opt {
                    let mut attempts = 0;
                    let max_attempts = 3;

                    while attempts < max_attempts {
                        let input_pass = {
                            let mut input = String::new();
                            println!("Enter your password: ");
                            io::stdin()
                                .read_line(&mut input)
                                .context("Failed to read password")?;
                            input.trim().to_string()
                        };

                        if user.verify_password(&input_pass) {
                            println!("Successfully signed in!");
                            break;
                        } else {
                            println!("Password incorrect!");
                            attempts += 1;
                        }

                        if attempts == max_attempts {
                            println!("Maximum attempts reached. Access denied.");
                        }
                    }
                } else {
                    println!("User not found!");
                }
            }
            menu::Menu::Exit => break,
            menu::Menu::Unknown => println!("Unknown option, try again!"),
        }

        menu::Menu::print_menu();
    }

    Ok(())
}