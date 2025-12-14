use periodic_table::Element;

fn letterify(input: &str) -> String {
    input
        .chars()
        .filter(|c: &char| c.is_ascii_alphabetic())
        .collect()
}

fn eat_leftovers(input: &str) -> (Option<&'static Element>, &str) {
    if input.len() >= 2 {
        (None, &input[2..])
    } else if !input.is_empty() {
        (None, &input[1..])
    } else {
        (None, "")
    }
}

fn eat_long(input: &str) -> Option<(&'static Element, &str)> {
    if input.len() < 2 {
        return None;
    }
    if let Some(element) = as_element(&input[0..2]) {
        Some((element, &input[2..]))
    } else {
        // println!("lost: {}", &input[0..2]);
        None
    }
}

fn eat_short(input: &str) -> Option<(&'static Element, &str)> {
    if input.is_empty() {
        return None;
    }
    if let Some(element) = as_element(&input[0..1]) {
        Some((element, &input[1..]))
    } else {
        // println!("lost: {}", &input[0..1]);
        None
    }
}

fn take_as_element(input: &str) -> (Option<&'static Element>, &str) {
    if let Some((element, rest)) = eat_long(input) {
        (Some(element), rest)
    } else if let Some((element, rest)) = eat_short(input) {
        (Some(element), rest)
    } else {
        eat_leftovers(input)
    }
}

fn as_element(input: &str) -> Option<&'static Element> {
    let table = periodic_table::periodic_table();
    table
        .iter()
        .find(|element| element.symbol.eq_ignore_ascii_case(input))
        .map(|v| &**v)
}

fn parse_as_element(message: &str) -> Vec<&'static Element> {
    let mut store = &letterify(message)[..];
    println!("{message}");

    let mut elements = Vec::new();

    let mut safety = 0;

    while !store.is_empty() && safety < 10 {
        let (element, rest) = take_as_element(store);
        store = dbg!(rest);
        if let Some(element) = element {
            elements.push(element);
        } else {
            safety += 1;
        }
    }
    elements
}

fn main() {
    let message = letterify("Second Breakfast");

    let elements = parse_as_element(&message);

    println!(
        "{:#?}",
        elements
            .into_iter()
            .map(|e| format!("{:<2} - {:<10} ({:>3})", e.symbol, e.name, e.atomic_number))
            .collect::<Vec<_>>()
    );
}
