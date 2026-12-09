use std::io::Stdout;

enum Instruction {
    ClearScreen,
    MoveCursor { x: u16, y: u16 },
    Red,
    Draw(String),
}

fn exec(instruction: Instruction) {
    // Write the match statement here that
    // makes the program output "hello world" in red text
    match instruction {
	Instruction::MoveCursor { x, y } => {if x > 80 || y > 50 {
	    println!("Out of range");
	} else {
	    move_cursor(x, y)}
	},
	Instruction::ClearScreen => clear_screen(),
	Instruction::Red => set_red(),
	Instruction::Draw(text) => println!("{text}"), //text
    }
}

fn clear_screen() {
    print!("\x1b[2J")
}

fn set_red() {
    print!("\x1b[1;31m")
}

fn move_cursor(x: u16, y: u16) {
    print!("\x1b[{x};{y}H")
}

fn main() {
    exec(Instruction::MoveCursor { x: 0, y: 0 });
    exec(Instruction::ClearScreen);
    exec(Instruction::Red);
    exec(Instruction::Draw("hello world".to_string()));

    // move_cursor(0, 0);
    // clear_screen();
    // set_red();
    // print!("hello");
    // print!(" ");
    // print!("world");
    // println!("");
}
