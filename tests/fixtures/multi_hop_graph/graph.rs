pub fn leaf_a2() -> &'static str {
    "a2"
}

pub fn leaf_b2() -> &'static str {
    "b2"
}

pub fn mid_a1() -> &'static str {
    leaf_a2()
}

pub fn mid_b1() -> &'static str {
    leaf_b2()
}

pub fn start_a() -> &'static str {
    mid_a1()
}

pub fn start_b() -> &'static str {
    mid_b1()
}

pub fn caller_of_mid_a1() -> &'static str {
    mid_a1()
}

pub fn caller_of_mid_b1() -> &'static str {
    mid_b1()
}
