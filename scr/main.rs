use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Будь ласка, вкажіть шлях до файлу.");
        return;
    }

    let file_path = &args[1];

    let content = fs::read_to_string(file_path);

    let content = match content {
        Ok(text) => text,
        Err(_) => {
            println!("Не вдалося відкрити файл.");
            return;
        }
    };

    let word_count = content.split_whitespace().count();

    println!("Кількість слів: {}", word_count);
}