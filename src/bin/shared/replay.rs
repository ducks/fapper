// Compiled-in trusted fixture. Do not accept arbitrary commands from CI artifacts.
use fapper::Button;
#[derive(Debug, PartialEq)]
pub enum Step {
    Launch,
    Screen(u32),
    Press(Button),
    Exited,
}
pub fn steps() -> impl Iterator<Item = Step> {
    let mut lines = include_str!("../../../tests/counter.replay").lines();
    assert_eq!(lines.next(), Some("v1 counter"));
    lines.map(|line| match line {
        "launch" => Step::Launch,
        "press OK" => Step::Press(Button::Ok),
        "press BACK" => Step::Press(Button::Back),
        "exited" => Step::Exited,
        _ => Step::Screen(
            line.strip_prefix("screen ")
                .expect("unknown step")
                .parse()
                .unwrap(),
        ),
    })
}
