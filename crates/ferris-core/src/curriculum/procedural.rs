//! Lightweight deterministic procedural Rust puzzle generator.
//! Zero extra dependencies, tiny footprint (~few KB), endless compilable challenges!

use crate::model::SandboxCategory;

/// Lightweight SplitMix64 PRNG for deterministic, reproducible puzzles from any seed.
#[derive(Debug, Clone)]
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn range_u64(&mut self, lo: u64, hi_inclusive: u64) -> u64 {
        let span = hi_inclusive.saturating_sub(lo).saturating_add(1);
        lo + (self.next_u64() % span.max(1))
    }

    fn range_i32(&mut self, lo: i32, hi_inclusive: i32) -> i32 {
        let span = (hi_inclusive as i64 - lo as i64 + 1).max(1) as u64;
        lo + (self.next_u64() % span) as i32
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let idx = (self.next_u64() as usize) % items.len();
        &items[idx]
    }
}

/// Archetypes supported by the procedural puzzle generator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PuzzleArchetype {
    ArithmeticFn,
    GreetingFormat,
    MatchClassifier,
    CustomFizzBuzz,
    VecFilterSum,
    OptionDefault,
    TupleSwap,
    StructMethod,
    StringWords,
    SliceMax,
}

impl PuzzleArchetype {
    pub const ALL: [PuzzleArchetype; 10] = [
        PuzzleArchetype::ArithmeticFn,
        PuzzleArchetype::GreetingFormat,
        PuzzleArchetype::MatchClassifier,
        PuzzleArchetype::CustomFizzBuzz,
        PuzzleArchetype::VecFilterSum,
        PuzzleArchetype::OptionDefault,
        PuzzleArchetype::TupleSwap,
        PuzzleArchetype::StructMethod,
        PuzzleArchetype::StringWords,
        PuzzleArchetype::SliceMax,
    ];

    /// Subset unlocked in Free Demo builds.
    pub const DEMO_ALLOWED: [PuzzleArchetype; 2] = [
        PuzzleArchetype::ArithmeticFn,
        PuzzleArchetype::GreetingFormat,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PuzzleArchetype::ArithmeticFn => "Math Function",
            PuzzleArchetype::GreetingFormat => "String Formatting",
            PuzzleArchetype::MatchClassifier => "Match Classifier",
            PuzzleArchetype::CustomFizzBuzz => "Custom FizzBuzz",
            PuzzleArchetype::VecFilterSum => "Iterator Filter & Sum",
            PuzzleArchetype::OptionDefault => "Option & Unwrap",
            PuzzleArchetype::TupleSwap => "Tuple Transform",
            PuzzleArchetype::StructMethod => "Struct Method",
            PuzzleArchetype::StringWords => "Word Filter",
            PuzzleArchetype::SliceMax => "Slice Max",
        }
    }
}

/// An owned, live-compilable Sandbox puzzle synthesized from a seed.
#[derive(Debug, Clone)]
pub struct GeneratedPuzzle {
    pub id: String,
    pub seed: u64,
    pub archetype: PuzzleArchetype,
    pub title: String,
    pub category: SandboxCategory,
    pub difficulty: &'static str,
    pub description: String,
    pub starter_code: String,
    pub solution_code: String,
    pub expected_output_contains: String,
    pub xp_reward: u32,
}

/// Generates a fresh, guaranteed-solvable Rust puzzle from `seed`.
/// Pass `None` for `archetype` to pick one deterministically from the seed.
pub fn generate_puzzle(seed: u64, archetype: Option<PuzzleArchetype>) -> GeneratedPuzzle {
    let mut rng = Rng::new(seed);
    let chosen = archetype.unwrap_or_else(|| *rng.pick(&PuzzleArchetype::ALL));
    let id = format!("proc-{}-{seed:08x}", chosen as u8);

    match chosen {
        PuzzleArchetype::ArithmeticFn => gen_arithmetic(&mut rng, id, seed),
        PuzzleArchetype::GreetingFormat => gen_greeting(&mut rng, id, seed),
        PuzzleArchetype::MatchClassifier => gen_match_classifier(&mut rng, id, seed),
        PuzzleArchetype::CustomFizzBuzz => gen_custom_fizzbuzz(&mut rng, id, seed),
        PuzzleArchetype::VecFilterSum => gen_vec_filter_sum(&mut rng, id, seed),
        PuzzleArchetype::OptionDefault => gen_option_default(&mut rng, id, seed),
        PuzzleArchetype::TupleSwap => gen_tuple_swap(&mut rng, id, seed),
        PuzzleArchetype::StructMethod => gen_struct_method(&mut rng, id, seed),
        PuzzleArchetype::StringWords => gen_string_words(&mut rng, id, seed),
        PuzzleArchetype::SliceMax => gen_slice_max(&mut rng, id, seed),
    }
}

fn gen_arithmetic(rng: &mut Rng, id: String, seed: u64) -> GeneratedPuzzle {
    let names = ["score", "compute", "scale_add", "energy", "linear"];
    let fn_name = *rng.pick(&names);
    let m = rng.range_i32(2, 9);
    let b = rng.range_i32(1, 25);
    let x1 = rng.range_i32(2, 12);
    let x2 = rng.range_i32(13, 25);
    let expected = format!("{},{}", m * x1 + b, m * x2 + b);

    let starter_code = format!(
        "fn {fn_name}(x: i32) -> i32 {{\n\
             // TODO: return x * {m} + {b}\n\
             0\n\
         }}\n\n\
         fn main() {{\n\
             println!(\"{{}},{{}}\", {fn_name}({x1}), {fn_name}({x2}));\n\
         }}\n"
    );
    let solution_code = format!(
        "fn {fn_name}(x: i32) -> i32 {{\n\
             x * {m} + {b}\n\
         }}\n\n\
         fn main() {{\n\
             println!(\"{{}},{{}}\", {fn_name}({x1}), {fn_name}({x2}));\n\
         }}\n"
    );

    GeneratedPuzzle {
        id,
        seed,
        archetype: PuzzleArchetype::ArithmeticFn,
        title: format!("Linear Function: {fn_name}"),
        category: SandboxCategory::Basics,
        difficulty: "Starter",
        description: format!(
            "Implement `{fn_name}(x: i32) -> i32` so it returns `x * {m} + {b}` using an implicit return expression (no trailing semicolon)."
        ),
        starter_code,
        solution_code,
        expected_output_contains: expected,
        xp_reward: 15,
    }
}

fn gen_greeting(rng: &mut Rng, id: String, seed: u64) -> GeneratedPuzzle {
    let names = ["Ferris", "Ada", "Grace", "Linus", "Nora", "Tariq", "Maya", "Owen"];
    let items = ["crates", "lessons", "puzzles", "modules", "tests"];
    let verbs = ["shipped", "solved", "built", "checked", "mastered"];
    let name = *rng.pick(&names);
    let item = *rng.pick(&items);
    let verb = *rng.pick(&verbs);
    let count = rng.range_u64(3, 42);
    let expected = format!("{name} {verb} {count} {item}!");

    let starter_code = format!(
        "fn main() {{\n\
             let name = \"{name}\";\n\
             let count = {count};\n\
             // TODO: print \"{expected}\" using println! interpolation\n\
             println!(\"TODO\");\n\
         }}\n"
    );
    let solution_code = format!(
        "fn main() {{\n\
             let name = \"{name}\";\n\
             let count = {count};\n\
             println!(\"{{name}} {verb} {{count}} {item}!\");\n\
         }}\n"
    );

    GeneratedPuzzle {
        id,
        seed,
        archetype: PuzzleArchetype::GreetingFormat,
        title: format!("Format Banner: {name}"),
        category: SandboxCategory::Basics,
        difficulty: "Starter",
        description: format!(
            "Use `println!` formatting to print `{expected}` using the `name` and `count` bindings."
        ),
        starter_code,
        solution_code,
        expected_output_contains: expected,
        xp_reward: 15,
    }
}

fn gen_match_classifier(rng: &mut Rng, id: String, seed: u64) -> GeneratedPuzzle {
    let lo = rng.range_i32(10, 35);
    let hi = lo + rng.range_i32(25, 45);
    let vals = [lo - 1, lo, hi, hi + 1];
    let labels = [("low", "mid", "high"), ("cold", "warm", "hot"), ("bronze", "silver", "gold")];
    let (l1, l2, l3) = *rng.pick(&labels);
    let expected = format!(
        "{}:{l1},{}:{l2},{}:{l2},{}:{l3}",
        vals[0], vals[1], vals[2], vals[3]
    );

    let starter_code = format!(
        "fn classify(n: i32) -> &'static str {{\n\
             // TODO: match n:\n\
             //   n < {lo}       => \"{l1}\"\n\
             //   {lo}..={hi}   => \"{l2}\"\n\
             //   _             => \"{l3}\"\n\
             \"\"\n\
         }}\n\n\
         fn main() {{\n\
             let out: Vec<String> = [{}, {}, {}, {}]\n\
                 .iter()\n\
                 .map(|&n| format!(\"{{n}}:{{}}\", classify(n)))\n\
                 .collect();\n\
             println!(\"{{}}\", out.join(\",\"));\n\
         }}\n",
        vals[0], vals[1], vals[2], vals[3]
    );
    let solution_code = format!(
        "fn classify(n: i32) -> &'static str {{\n\
             match n {{\n\
                 n if n < {lo} => \"{l1}\",\n\
                 {lo}..={hi} => \"{l2}\",\n\
                 _ => \"{l3}\",\n\
             }}\n\
         }}\n\n\
         fn main() {{\n\
             let out: Vec<String> = [{}, {}, {}, {}]\n\
                 .iter()\n\
                 .map(|&n| format!(\"{{n}}:{{}}\", classify(n)))\n\
                 .collect();\n\
             println!(\"{{}}\", out.join(\",\"));\n\
         }}\n",
        vals[0], vals[1], vals[2], vals[3]
    );

    GeneratedPuzzle {
        id,
        seed,
        archetype: PuzzleArchetype::MatchClassifier,
        title: format!("Match Range: {lo}..={hi}"),
        category: SandboxCategory::Syntax,
        difficulty: "Intermediate",
        description: format!(
            "Classify boundary integers using `match` with a guard and inclusive range: `n if n < {lo}` → `{l1}`, `{lo}..={hi}` → `{l2}`, otherwise `{l3}`."
        ),
        starter_code,
        solution_code,
        expected_output_contains: expected,
        xp_reward: 20,
    }
}

fn gen_custom_fizzbuzz(rng: &mut Rng, id: String, seed: u64) -> GeneratedPuzzle {
    let pairs = [(2, 3), (2, 5), (3, 4), (3, 5)];
    let (d1, d2) = *rng.pick(&pairs);
    let words = [("Ping", "Pong"), ("Snap", "Pop"), ("Rust", "Ox"), ("Zap", "Zoom")];
    let (w1, w2) = *rng.pick(&words);
    let limit = (d1 * d2) + rng.range_i32(0, 3);

    let mut seq = Vec::new();
    for i in 1..=limit {
        match (i % d1 == 0, i % d2 == 0) {
            (true, true) => seq.push(format!("{w1}{w2}")),
            (true, false) => seq.push(w1.to_string()),
            (false, true) => seq.push(w2.to_string()),
            (false, false) => seq.push(i.to_string()),
        }
    }
    let expected = seq.join(",");

    let starter_code = format!(
        "fn main() {{\n\
             let mut out = Vec::new();\n\
             for n in 1..={limit} {{\n\
                 // TODO: push \"{w1}{w2}\" if div by {d1} & {d2}, \"{w1}\" if {d1}, \"{w2}\" if {d2}, else n\n\
                 out.push(n.to_string());\n\
             }}\n\
             println!(\"{{}}\", out.join(\",\"));\n\
         }}\n"
    );
    let solution_code = format!(
        "fn main() {{\n\
             let mut out = Vec::new();\n\
             for n in 1..={limit} {{\n\
                 let item = match (n % {d1} == 0, n % {d2} == 0) {{\n\
                     (true, true) => \"{w1}{w2}\".to_string(),\n\
                     (true, false) => \"{w1}\".to_string(),\n\
                     (false, true) => \"{w2}\".to_string(),\n\
                     (false, false) => n.to_string(),\n\
                 }};\n\
                 out.push(item);\n\
             }}\n\
             println!(\"{{}}\", out.join(\",\"));\n\
         }}\n"
    );

    GeneratedPuzzle {
        id,
        seed,
        archetype: PuzzleArchetype::CustomFizzBuzz,
        title: format!("{w1}{w2} ({d1} & {d2})"),
        category: SandboxCategory::Syntax,
        difficulty: "Intermediate",
        description: format!(
            "Build a comma-separated sequence for `1..={limit}`: multiples of `{d1}` → `{w1}`, `{d2}` → `{w2}`, both → `{w1}{w2}`, otherwise the number."
        ),
        starter_code,
        solution_code,
        expected_output_contains: expected,
        xp_reward: 25,
    }
}

fn gen_vec_filter_sum(rng: &mut Rng, id: String, seed: u64) -> GeneratedPuzzle {
    let mut nums: Vec<i32> = (0..6).map(|_| rng.range_i32(1, 19)).collect();
    let keep_even = rng.next_u64() % 2 == 0;
    let mult = rng.range_i32(2, 4);
    let matches_parity = |n: i32| if keep_even { n % 2 == 0 } else { n % 2 != 0 };
    if !nums.iter().any(|&n| matches_parity(n)) {
        nums[0] += 1;
    }
    let sum: i32 = nums
        .iter()
        .copied()
        .filter(|&n| matches_parity(n))
        .map(|n| n * mult)
        .sum();
    let parity = if keep_even { "even" } else { "odd" };
    let cond = if keep_even { "n % 2 == 0" } else { "n % 2 != 0" };
    let list_str = nums
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(", ");

    let starter_code = format!(
        "fn main() {{\n\
             let nums = vec![{list_str}];\n\
             // TODO: keep only {parity} numbers, multiply each by {mult}, and sum them\n\
             let total: i32 = -1;\n\
             println!(\"{{total}}\");\n\
         }}\n"
    );
    let solution_code = format!(
        "fn main() {{\n\
             let nums = vec![{list_str}];\n\
             let total: i32 = nums\n\
                 .into_iter()\n\
                 .filter(|n| {cond})\n\
                 .map(|n| n * {mult})\n\
                 .sum();\n\
             println!(\"{{total}}\");\n\
         }}\n"
    );

    GeneratedPuzzle {
        id,
        seed,
        archetype: PuzzleArchetype::VecFilterSum,
        title: format!("Filter {parity} × {mult}"),
        category: SandboxCategory::Iterators,
        difficulty: "Intermediate",
        description: format!(
            "Chain `.into_iter()`, `.filter(...)`, `.map(...)`, and `.sum()` to keep only {parity} numbers from `nums`, multiply each by `{mult}`, and print the sum."
        ),
        starter_code,
        solution_code,
        expected_output_contains: sum.to_string(),
        xp_reward: 20,
    }
}

fn gen_option_default(rng: &mut Rng, id: String, seed: u64) -> GeneratedPuzzle {
    let denom = rng.range_i32(2, 9);
    let quot = rng.range_i32(3, 15);
    let num = denom * quot;
    let fallback = rng.range_i32(-99, -20);
    let expected = format!("x={quot},y={fallback}");

    let starter_code = format!(
        "fn safe_div(a: i32, b: i32) -> Option<i32> {{\n\
             // TODO: return None if b == 0, else Some(a / b)\n\
             None\n\
         }}\n\n\
         fn main() {{\n\
             let x = safe_div({num}, {denom}).unwrap_or({fallback});\n\
             let y = safe_div({num}, 0).unwrap_or({fallback});\n\
             println!(\"x={{x}},y={{y}}\");\n\
         }}\n"
    );
    let solution_code = format!(
        "fn safe_div(a: i32, b: i32) -> Option<i32> {{\n\
             if b == 0 {{\n\
                 None\n\
             }} else {{\n\
                 Some(a / b)\n\
             }}\n\
         }}\n\n\
         fn main() {{\n\
             let x = safe_div({num}, {denom}).unwrap_or({fallback});\n\
             let y = safe_div({num}, 0).unwrap_or({fallback});\n\
             println!(\"x={{x}},y={{y}}\");\n\
         }}\n"
    );

    GeneratedPuzzle {
        id,
        seed,
        archetype: PuzzleArchetype::OptionDefault,
        title: "Safe Division Option".to_string(),
        category: SandboxCategory::Errors,
        difficulty: "Starter",
        description: format!(
            "Implement `safe_div(a, b)` returning `None` on divide-by-zero and `Some(a / b)` otherwise so `main` prints `{expected}`."
        ),
        starter_code,
        solution_code,
        expected_output_contains: expected,
        xp_reward: 18,
    }
}

fn gen_tuple_swap(rng: &mut Rng, id: String, seed: u64) -> GeneratedPuzzle {
    let a = rng.range_i32(10, 99);
    let b = rng.range_i32(1, 9);
    let expected = format!("{b}:{a}");

    let starter_code = format!(
        "fn swap_and_print(pair: (i32, i32)) -> (i32, i32) {{\n\
             // TODO: return (pair.1, pair.0)\n\
             pair\n\
         }}\n\n\
         fn main() {{\n\
             let (x, y) = swap_and_print(({a}, {b}));\n\
             println!(\"{{x}}:{{y}}\");\n\
         }}\n"
    );
    let solution_code = format!(
        "fn swap_and_print(pair: (i32, i32)) -> (i32, i32) {{\n\
             let (first, second) = pair;\n\
             (second, first)\n\
         }}\n\n\
         fn main() {{\n\
             let (x, y) = swap_and_print(({a}, {b}));\n\
             println!(\"{{x}}:{{y}}\");\n\
         }}\n"
    );

    GeneratedPuzzle {
        id,
        seed,
        archetype: PuzzleArchetype::TupleSwap,
        title: format!("Tuple Swap ({a}, {b})"),
        category: SandboxCategory::Ownership,
        difficulty: "Starter",
        description: format!(
            "Destructure the tuple `(first, second)` and return it reversed so `main` prints `{expected}`."
        ),
        starter_code,
        solution_code,
        expected_output_contains: expected,
        xp_reward: 15,
    }
}

fn gen_struct_method(rng: &mut Rng, id: String, seed: u64) -> GeneratedPuzzle {
    let w = rng.range_u64(3, 19);
    let h = rng.range_u64(3, 19);
    let use_perimeter = rng.next_u64() % 2 == 0;
    let (method, ans) = if use_perimeter {
        ("perimeter", 2 * (w + h))
    } else {
        ("area", w * h)
    };
    let expected = ans.to_string();

    let starter_code = format!(
        "struct Rect {{\n\
             w: u64,\n\
             h: u64,\n\
         }}\n\n\
         impl Rect {{\n\
             fn {method}(&self) -> u64 {{\n\
                 // TODO: compute the rectangle's {method}\n\
                 0\n\
             }}\n\
         }}\n\n\
         fn main() {{\n\
             let r = Rect {{ w: {w}, h: {h} }};\n\
             println!(\"{{}}\", r.{method}());\n\
         }}\n"
    );
    let expr = if use_perimeter {
        "2 * (self.w + self.h)"
    } else {
        "self.w * self.h"
    };
    let solution_code = format!(
        "struct Rect {{\n\
             w: u64,\n\
             h: u64,\n\
         }}\n\n\
         impl Rect {{\n\
             fn {method}(&self) -> u64 {{\n\
                 {expr}\n\
             }}\n\
         }}\n\n\
         fn main() {{\n\
             let r = Rect {{ w: {w}, h: {h} }};\n\
             println!(\"{{}}\", r.{method}());\n\
         }}\n"
    );

    GeneratedPuzzle {
        id,
        seed,
        archetype: PuzzleArchetype::StructMethod,
        title: format!("Rect::{method} ({w}×{h})"),
        category: SandboxCategory::Types,
        difficulty: "Starter",
        description: format!(
            "Implement `Rect::{method}(&self) -> u64` on the `Rect` struct so it outputs `{expected}`."
        ),
        starter_code,
        solution_code,
        expected_output_contains: expected,
        xp_reward: 18,
    }
}

fn gen_string_words(rng: &mut Rng, id: String, seed: u64) -> GeneratedPuzzle {
    let phrases = [
        "fast safe fearless systems code",
        "cargo builds clean binary releases",
        "traits enable zero cost design",
        "match arms keep logic crystal clear",
    ];
    let text = *rng.pick(&phrases);
    let min_len = rng.range_u64(4, 6) as usize;
    let count = text
        .split_whitespace()
        .filter(|w| w.len() >= min_len)
        .count();
    let expected = count.to_string();

    let starter_code = format!(
        "fn main() {{\n\
             let text = \"{text}\";\n\
             // TODO: count words with length >= {min_len}\n\
             let count = 0;\n\
             println!(\"{{count}}\");\n\
         }}\n"
    );
    let solution_code = format!(
        "fn main() {{\n\
             let text = \"{text}\";\n\
             let count = text.split_whitespace().filter(|w| w.len() >= {min_len}).count();\n\
             println!(\"{{count}}\");\n\
         }}\n"
    );

    GeneratedPuzzle {
        id,
        seed,
        archetype: PuzzleArchetype::StringWords,
        title: format!("Count Words ≥ {min_len} chars"),
        category: SandboxCategory::Cli,
        difficulty: "Intermediate",
        description: format!(
            "Split `text` on whitespace and count how many words have `len() >= {min_len}`."
        ),
        starter_code,
        solution_code,
        expected_output_contains: expected,
        xp_reward: 20,
    }
}

fn gen_slice_max(rng: &mut Rng, id: String, seed: u64) -> GeneratedPuzzle {
    let mut vals: Vec<i32> = (0..6).map(|_| rng.range_i32(-20, 98)).collect();
    let max_val_raw = *vals.iter().max().unwrap_or(&0);
    if vals[0] == max_val_raw {
        // Strictly guarantee nums[0] < max so unmodified starter code can never pass (even on ties!).
        vals[0] = vals[0].saturating_sub(1);
        if vals.iter().skip(1).all(|&v| v < max_val_raw) {
            vals[1] = max_val_raw;
        }
    }
    let max_val = *vals.iter().max().unwrap_or(&0);
    let list_str = vals
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let expected = max_val.to_string();

    let starter_code = format!(
        "fn find_max(nums: &[i32]) -> i32 {{\n\
             // TODO: return the largest element in nums (assume non-empty)\n\
             nums[0]\n\
         }}\n\n\
         fn main() {{\n\
             let data = [{list_str}];\n\
             println!(\"{{}}\", find_max(&data));\n\
         }}\n"
    );
    let solution_code = format!(
        "fn find_max(nums: &[i32]) -> i32 {{\n\
             *nums.iter().max().unwrap()\n\
         }}\n\n\
         fn main() {{\n\
             let data = [{list_str}];\n\
             println!(\"{{}}\", find_max(&data));\n\
         }}\n"
    );

    GeneratedPuzzle {
        id,
        seed,
        archetype: PuzzleArchetype::SliceMax,
        title: "Slice Maximum".to_string(),
        category: SandboxCategory::Iterators,
        difficulty: "Starter",
        description: "Implement `find_max(nums: &[i32]) -> i32` using a loop or `.iter().max()` so it returns the largest value in the slice.".to_string(),
        starter_code,
        solution_code,
        expected_output_contains: expected,
        xp_reward: 18,
    }
}
