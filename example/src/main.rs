use lliw::Fg;
use std::time::Instant;
use synoptic::TokOpt;

pub static CODE: &str = "\
/*
Multiline comments
Work great
*/

pub fn main() -> bool {
	// Demonstrate syntax highlighting in Rust!
	println!(\"Full Unicode Support: 你好\");
    // Interpolation
    let name = \"peter\";
    println!(\"My name is {name}, nice to meet you!\");
    // Bye!
	return true;
}
";

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--demo") {
        demo();
    } else {
        benchmark();
    }
}

fn demo() {
    let code: Vec<String> = CODE.split('\n').map(|x| x.to_string()).collect();
    let mut h = synoptic::from_extension("rs", 4).unwrap();
    h.run(&code);
    for (y, line) in code.iter().enumerate() {
        print!("{: <3} |", y);
        for token in h.line(y, line) {
            match token {
                TokOpt::Some(text, kind) => print!("{}{text}{}", colour(&kind), Fg::Reset),
                TokOpt::None(text) => print!("{text}"),
            }
        }
        println!();
    }
}

fn colour(kind: &str) -> Fg {
    match kind {
        "string" => Fg::Rgb(54, 161, 102),
        "boolean" => Fg::Rgb(54, 161, 102),
        "comment" => Fg::Rgb(108, 107, 90),
        "digit" => Fg::Rgb(157, 108, 124),
        "keyword" => Fg::Rgb(91, 157, 72),
        "attribute" => Fg::Rgb(95, 145, 130),
        "character" => Fg::Rgb(125, 151, 38),
        "namespace" => Fg::Rgb(125, 151, 38),
        "struct" => Fg::Rgb(125, 151, 38),
        "operator" => Fg::Rgb(125, 151, 38),
        "header" => Fg::Rgb(54, 161, 102),
        "reference" => Fg::Rgb(125, 151, 38),
        "type" => Fg::Rgb(165, 152, 13),
        "function" => Fg::Rgb(174, 115, 19),
        "macro" => Fg::Rgb(157, 108, 124),
        "heading" => Fg::Rgb(174, 115, 19),
        "tag" => Fg::Rgb(174, 115, 19),
        "bold" => Fg::Rgb(157, 108, 124),
        "strikethrough" => Fg::Rgb(54, 161, 102),
        "italic" => Fg::Rgb(125, 151, 38),
        "block" => Fg::Rgb(125, 151, 38),
        "table" => Fg::Rgb(125, 151, 38),
        "linebreak" => Fg::Rgb(54, 161, 102),
        "math" => Fg::Rgb(54, 161, 102),
        "footnote" => Fg::Rgb(108, 107, 90),
        "quote" => Fg::Rgb(157, 108, 124),
        "list" => Fg::Rgb(91, 157, 72),
        "image" => Fg::Rgb(125, 151, 38),
        "link" => Fg::Rgb(165, 152, 13),
        "key" => Fg::Rgb(165, 152, 13),
        _ => panic!("Unknown token name {kind}"),
    }
}

fn benchmark() {
    // Keep the input fixed so timings remain comparable as the library changes.
    let sample: Vec<_> = CODE
        .lines()
        .chain([
            "fn calculate(x: usize) -> usize { x * 42 + 1 }",
            "    let value = Some(calculate(3));",
            "    // A line with no active syntax after this comment.",
            "",
        ])
        .map(str::to_owned)
        .collect();
    let file: Vec<_> = sample.iter().cycle().take(16_384).cloned().collect();
    let mut h = synoptic::from_extension("rs", 4).unwrap();
    h.run(&file);

    for (length, iterations) in [(10, 1_000), (100, 200), (1_000, 40), (file.len(), 8)] {
        let lines = &file[..length];
        measure(&format!("run {length:>5} lines"), iterations, || {
            h.run(std::hint::black_box(lines));
            std::hint::black_box(&h.tokens);
        });
    }

    let mut buffer = synoptic::from_extension("rs", 4).unwrap();
    measure("append  1000 lines", 8, || {
        buffer.run(&[]);
        for line in &file[..1_000] {
            buffer.append(std::hint::black_box(line));
        }
        std::hint::black_box(&buffer.tokens);
    });

    measure("render  1000 lines", 30, || {
        for (y, line) in file[..1_000].iter().enumerate() {
            std::hint::black_box(h.line(y, std::hint::black_box(line)));
        }
    });

    for (label, y) in [
        ("edit near start", sample.len()),
        (
            "edit near end",
            (file.len() / sample.len() - 2) * sample.len(),
        ),
    ] {
        let original = &file[y];
        let replacement = "let value = compute(42);";
        measure(label, 100, || {
            h.edit(y, std::hint::black_box(replacement));
            std::hint::black_box(&h.tokens);
            h.edit(y, std::hint::black_box(original));
            std::hint::black_box(&h.tokens);
        });
    }

    // Exercise state convergence while a bounded token still spans the rest of the file.
    let mut comment = vec!["comment body".to_owned(); file.len()];
    comment[0] = "/*".to_owned();
    comment.last_mut().unwrap().push_str(" */");
    h.run(&comment);
    measure("edit inside comment", 100, || {
        h.edit(1, std::hint::black_box("let value = compute(42);"));
        std::hint::black_box(&h.tokens);
        h.edit(1, std::hint::black_box(&comment[1]));
        std::hint::black_box(&h.tokens);
    });
}

fn measure(label: &str, iterations: u32, mut operation: impl FnMut()) {
    operation();
    let mut samples = [std::time::Duration::ZERO; 5];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..iterations {
            operation();
        }
        *sample = start.elapsed() / iterations;
    }
    samples.sort_unstable();
    println!("{label:<22} {:>12?}", samples[samples.len() / 2]);
}
