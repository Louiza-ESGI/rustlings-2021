// primitive_types5.rs
// Destructure the `cat` tuple so that the println will work.
// Execute `rustlings hint primitive_types5` for hints!

// I AM DONE

fn main() {
    let cat = ("Furry McFurson", 3.5);
    //comme ça
    let (name, age) = cat;

    /*ou comme ça
    let name = cat.0;
    let age = cat.1;*/

    println!("{} is {} years old.", name, age);
}
