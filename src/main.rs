use::std::io;
use rand::RngExt;


struct Cells {
    cell_1 : String,
    cell_2 : String,
    cell_3 : String,
    cell_4 : String,
    cell_5 : String,
    cell_6 : String,
    cell_7 : String,
    cell_8 : String,
    cell_9 : String,}
struct Player {
    sing : String,
}


fn main() {
    let mut map = Cells{
        cell_1 : String::from(" "),
        cell_2 : String::from(" "),
        cell_3 : String::from(" "),
        cell_4 : String::from(" "),
        cell_5 : String::from(" "),
        cell_6 : String::from(" "),
        cell_7 : String::from(" "),
        cell_8 : String::from(" "),
        cell_9 : String::from(" "),
    };
    let mut player = Player{
        sing: String::new(),
    };
    let mut enemy = Player{
        sing: String::new(),
    };

    let mut rng = rand::rng();

    println!("КРЕСТИКИ НОЛИКИ");
    println!("перед началом игры выбери:");
    println!("1 - крестик");
    println!("2 - нолик");

    let mut answer = String::new();
    io::stdin().read_line(&mut answer);

    if answer.trim() == "1"{
        player.sing = "X".to_string();
        enemy.sing = "O".to_string();
        println!("выбран знак: {}", player.sing);
        println!("ваш враг: {}", enemy.sing)
    }
    else if answer.trim() == "2"{
        player.sing = "O".to_string();
        enemy.sing = "X".to_string();
        println!("выбран знак: {}", player.sing);
        println!("ваш враг: {}", enemy.sing)
    }
    else{
        println!("возможно вы ввели не тот знак перезапустите код ")
    }
    println!("");
    println!("для начала игры нажмите: r");
    println!("для выхода из игры нажмите: e");
    let mut run = String::new();
    io::stdin().read_line(&mut run);
    if run.trim() == "r"{
        loop {
            step(&mut map,&mut player, &mut rng,&mut enemy);
            let s = &player.sing; // сократим для удобства чтения

            if (map.cell_1 == *s && map.cell_2 == *s && map.cell_3 == *s) // верхняя горизонталь
                || (map.cell_4 == *s && map.cell_5 == *s && map.cell_6 == *s) // средняя горизонталь
                || (map.cell_7 == *s && map.cell_8 == *s && map.cell_9 == *s) // нижняя горизонталь
                || (map.cell_1 == *s && map.cell_4 == *s && map.cell_7 == *s) // левая вертикаль
                || (map.cell_2 == *s && map.cell_5 == *s && map.cell_8 == *s) // средняя вертикаль
                || (map.cell_3 == *s && map.cell_6 == *s && map.cell_9 == *s) // правая вертикаль
                || (map.cell_1 == *s && map.cell_5 == *s && map.cell_9 == *s) // главная диагональ (\)
                || (map.cell_3 == *s && map.cell_5 == *s && map.cell_7 == *s) // побочная диагональ (/)
            {
                println!("ПОБЕДА!!!!!!");
                break; // выходим из игрового цикла
            }
            let e = &enemy.sing; // например, "O", если игрок играет за "X"

            if (map.cell_1 == *e && map.cell_2 == *e && map.cell_3 == *e)
                || (map.cell_4 == *e && map.cell_5 == *e && map.cell_6 == *e)
                || (map.cell_7 == *e && map.cell_8 == *e && map.cell_9 == *e)
                || (map.cell_1 == *e && map.cell_4 == *e && map.cell_7 == *e)
                || (map.cell_2 == *e && map.cell_5 == *e && map.cell_8 == *e)
                || (map.cell_3 == *e && map.cell_6 == *e && map.cell_9 == *e)
                || (map.cell_1 == *e && map.cell_5 == *e && map.cell_9 == *e)
                || (map.cell_3 == *e && map.cell_5 == *e && map.cell_7 == *e)
            {
                println!("ПОРАЖЕНИЕ! Победил бот.");
                break;
            }


        }
    }
    else if run.trim() == "e" {
        return;
    }
}

fn step (map: &mut Cells, player: &mut Player, rng: &mut rand::rngs::ThreadRng,enemy: &mut Player ) {
    println!("_____________");
    println!("|{:^3}|{:^3}|{:^3}|", map.cell_1, map.cell_2, map.cell_3);
    println!("|---+---+---|");
    println!("|{:^3}|{:^3}|{:^3}|", map.cell_4, map.cell_5, map.cell_6);
    println!("|---+---+---|");
    println!("|{:^3}|{:^3}|{:^3}|", map.cell_7, map.cell_8, map.cell_9);
    println!("‾‾‾‾‾‾‾‾‾‾‾‾‾");
    println!("");
    println!("___________________________");
    println!("выбери куда будешь ходить");
    println!("верхний ряд: 1 , 2 , 3");
    println!("средний ряд: 4 , 5 , 6");
    println!("нижний  ряд: 7 , 8 , 9");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice);
    match choice.as_str().trim() {
        "1" => {
            if map.cell_1 == "X" || map.cell_1 == "O" {
                println!("клетка уже занята выбери другую")
            }
            else { map.cell_1 = player.sing.clone(); }
        }
        "2" => {
            if map.cell_2 == "X" || map.cell_2 == "O" {
                println!("клетка уже занята выбери другую")
            }
            else { map.cell_2 = player.sing.clone(); }
        }
        "3" => {
            if map.cell_3 == "X" || map.cell_3 == "O" {
                println!("клетка уже занята выбери другую")
            }
            else { map.cell_3 = player.sing.clone(); }
        }
        "4" => {
            if map.cell_4 == "X" || map.cell_4 == "O" {
                println!("клетка уже занята выбери другую")
            }
            else { map.cell_4 = player.sing.clone(); }
        }
        "5" => {
            if map.cell_5 == "X" || map.cell_5 == "O" {
                println!("клетка уже занята выбери другую")
            }
            else { map.cell_5 = player.sing.clone(); }
        }
        "6" => {
            if map.cell_6 == "X" || map.cell_6 == "O" {
                println!("клетка уже занята выбери другую")
            }
            else { map.cell_6 = player.sing.clone(); }
        }
        "7" => {
            if map.cell_7 == "X" || map.cell_7 == "O" {
                println!("клетка уже занята выбери другую")
            }
            else { map.cell_7 = player.sing.clone(); }
        }
        "8" => {
            if map.cell_8 == "X" || map.cell_8 == "O" {
                println!("клетка уже занята выбери другую")
            }
            else { map.cell_8 = player.sing.clone(); }
        }
        "9" => {
            if map.cell_9 == "X" || map.cell_9 == "O" {
                println!("клетка уже занята выбери другую")
            }
            else { map.cell_9 = player.sing.clone(); }
        }
        _ =>  println!("Неверный ввод! Введи число от 1 до 9")}

        let mut num ;
        loop {
            num = rng.random_range(1..=9);
            match num.to_string().as_str().trim() {
                "1" => {
                    if map.cell_1 == "X" || map.cell_1 == "O" {

                    }
                    else { map.cell_1 = enemy.sing.clone();
                    break}
                }
                "2" => {
                    if map.cell_2 == "X" || map.cell_2 == "O" {

                    }
                    else { map.cell_2 = enemy.sing.clone();
                        break
                    }
                }
                "3" => {
                    if map.cell_3 == "X" || map.cell_3 == "O" {

                    }
                    else { map.cell_3 = enemy.sing.clone(); break }
                }
                "4" => {
                    if map.cell_4 == "X" || map.cell_4 == "O" {

                    }
                    else { map.cell_4 = enemy.sing.clone(); break }
                }
                "5" => {
                    if map.cell_5 == "X" || map.cell_5 == "O" {

                    }
                    else { map.cell_5 = enemy.sing.clone(); break }
                }
                "6" => {
                    if map.cell_6 == "X" || map.cell_6 == "O" {

                    }
                    else { map.cell_6 = enemy.sing.clone(); break }
                }
                "7" => {
                    if map.cell_7 == "X" || map.cell_7 == "O" {

                    }
                    else { map.cell_7 = enemy.sing.clone(); break }
                }
                "8" => {
                    if map.cell_8 == "X" || map.cell_8 == "O" {

                    }
                    else { map.cell_8 = enemy.sing.clone(); break }
                }
                "9" => {
                    if map.cell_9 == "X" || map.cell_9 == "O" {

                    }
                    else { map.cell_9 = enemy.sing.clone(); break }
                }
                _ =>{}
        }
    }
}
