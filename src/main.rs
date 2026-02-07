use std::io::Write;

fn main() {
    let pink = "\x1b[38;5;13m";
    let green = "\x1b[38;5;10m";
    let blue = "\x1b[38;5;45m";
    // let white = "\x1b[37m";
    let mut prompt_buffer = String::new();
    loop {
        print!("{}[{}bustopher{}@{}archlinux{}]{}$ ", green, pink, green, blue, green, green);
        //if you dont flush stdout, it never prints apparently
        std::io::stdout().flush().unwrap();
        std::io::stdin()
            .read_line(&mut prompt_buffer)
            .expect("Failed to read line");


        let _output = std::process::Command::new("sh")
            .arg("-c")
            .arg(prompt_buffer.trim())
            // .output()
            .status()
            .expect("Failed to execute command");

        prompt_buffer.clear();

        // println!("{}", _output);

    }
}
