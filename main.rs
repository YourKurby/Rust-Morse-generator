fn main() {
    use std::io::{stdin, stdout, Write};

    let mut s = String::new();
    print!("Please enter some text: ");
    let _ = stdout().flush();

    stdin().read_line(&mut s).expect("Did not enter a correct string");

    // .trim_end() removes all trailing whitespace, including \r and \n
    let trimmed = s.trim_end();
    for c in trimmed.chars() {
        match c
        {
            'a' | 'A' => print!(".-"),    'b' | 'B' => print!("-..."),  'c' | 'C' => print!("-.-."),  'd' | 'D' => print!("-.."),
            'e'  | 'E' => print!("."),    'f' | 'F' => print!("..-."),  'g' | 'G' => print!("--."),   'h' | 'H' => print!("...."),
            'i'  | 'I' => print!(".."),    'j' | 'J' => print!(".---"),  'k' | 'K' => print!("-.-"),   'l' | 'L' => print!(".-.."),
            'm' | 'M' => print!("--"),    'n' | 'N' => print!("-."),    'o' | 'O' => print!("---"),   'p' | 'P' => print!(".--."),
            'q' | 'Q' => print!("--.-"),  'r' | 'R' => print!(".-."),   's' | 'S' => print!("..."),   't' | 'T' => print!("-"),
            'u' | 'U' => print!("..-"),   'v' | 'V' => print!("...-"),  'w' | 'W' => print!(".--"),   'x' | 'X' => print!("-..-"),
            'y' | 'Y' => print!("-.--"),  'z' | 'Z' => print!("--.."),
            '1' => print!(".----"), '2' => print!("..---"), '3' => print!("...--"), '4' => print!("....-"),
            '5' => print!("....."), '6' => print!("-...."), '7' => print!("--..."), '8' => print!("---.."),
            '9' => print!("----."), '0' => print!("-----"),
            ' ' => print!("/"), // Use a forward slash for spaces between words
            _ => print!(""),    // Ignore punctuation we don't know
        }
    }
}
