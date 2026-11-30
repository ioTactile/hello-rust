#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Key {
    Digit(u8),
    Point,
    Op(Op),
    Equals,
    Clear,
    Negate,
    Percent,
    Backspace,
}

impl Key {
    pub fn from_char(c: char) -> Option<Key> {
        match c {
            '0'..='9' => Some(Key::Digit(c as u8 - b'0')),
            '.' => Some(Key::Point),
            '+' => Some(Key::Op(Op::Add)),
            '-' => Some(Key::Op(Op::Subtract)),
            '*' => Some(Key::Op(Op::Multiply)),
            '/' => Some(Key::Op(Op::Divide)),
            '%' => Some(Key::Percent),
            '=' => Some(Key::Equals),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl Op {
    fn apply(self, left: f64, right: f64) -> Option<f64> {
        let result = match self {
            Op::Add => left + right,
            Op::Subtract => left - right,
            Op::Multiply => left * right,
            Op::Divide => left / right,
        };
        result.is_finite().then_some(result)
    }
}

#[derive(Debug)]
enum Entry {
    Typing(String),
    Computed(f64),
}

#[derive(Debug, Default)]
pub struct Calculator {
    entry: Option<Entry>,
    accumulator: f64,
    pending: Option<Op>,
    error: bool,
}

impl Calculator {
    pub fn press(&mut self, key: Key) {
        if self.error && key != Key::Clear {
            return;
        }
        match key {
            Key::Clear => *self = Self::default(),
            Key::Backspace => {
                if let Some(Entry::Typing(text)) = &mut self.entry {
                    text.pop();
                    if matches!(text.as_str(), "" | "-" | "-0") {
                        *text = "0".to_string();
                    }
                }
            }
            Key::Percent => {
                let value = self.current_value() / 100.0;
                self.entry = Some(Entry::Computed(value));
            }
            Key::Negate => match &mut self.entry {
                Some(Entry::Typing(text)) if *text == "0" => {}
                Some(Entry::Typing(text)) => {
                    if text.starts_with('-') {
                        text.remove(0);
                    } else {
                        text.insert(0, '-');
                    }
                }
                Some(Entry::Computed(value)) => *value = -*value,
                None => self.accumulator = -self.accumulator,
            },
            Key::Digit(d) => {
                let text = self.typing();
                if text.chars().filter(char::is_ascii_digit).count() >= SIGNIFICANT_DIGITS {
                    return;
                }
                if *text == "0" {
                    text.clear();
                }
                text.push_str(&d.to_string());
            }
            Key::Point => {
                let text = self.typing();
                if text.contains('.') {
                    return;
                }
                if text.is_empty() {
                    text.push('0');
                }
                text.push('.');
            }
            Key::Op(op) => {
                if self.entry.is_some() {
                    self.resolve_pending();
                }
                self.pending = Some(op);
            }
            Key::Equals => self.resolve_pending(),
        }
    }

    fn typing(&mut self) -> &mut String {
        if !matches!(self.entry, Some(Entry::Typing(_))) {
            self.entry = Some(Entry::Typing(String::new()));
        }
        match &mut self.entry {
            Some(Entry::Typing(text)) => text,
            _ => unreachable!("entry was just set to Typing"),
        }
    }

    fn resolve_pending(&mut self) {
        let value = self.current_value();
        let result = match self.pending.take() {
            Some(op) => op.apply(self.accumulator, value),
            None => Some(value),
        };
        self.store(result);
    }

    fn store(&mut self, result: Option<f64>) {
        match result {
            Some(value) => self.accumulator = value,
            None => self.error = true,
        }
        self.entry = None;
    }

    fn current_value(&self) -> f64 {
        match &self.entry {
            Some(Entry::Typing(text)) => text.parse().unwrap_or(0.0),
            Some(Entry::Computed(value)) => *value,
            None => self.accumulator,
        }
    }

    pub fn display(&self) -> String {
        if self.error {
            return "Error".to_string();
        }
        match &self.entry {
            Some(Entry::Typing(text)) => text.clone(),
            Some(Entry::Computed(value)) => format_number(*value),
            None => format_number(self.accumulator),
        }
    }
}

const SIGNIFICANT_DIGITS: usize = 12;
const PLAIN_RANGE: std::ops::Range<f64> = 1e-6..1e12;

fn format_number(value: f64) -> String {
    let rounded: f64 = format!("{value:.prec$e}", prec = SIGNIFICANT_DIGITS - 1)
        .parse()
        .expect("scientific notation round-trips through f64");
    if rounded == 0.0 {
        return "0".to_string();
    }
    if !PLAIN_RANGE.contains(&rounded.abs()) {
        return format!("{rounded:e}");
    }
    rounded.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(keys: &str) -> String {
        let mut calculator = Calculator::default();
        for c in keys.chars() {
            let key = match c {
                'C' => Key::Clear,
                '±' => Key::Negate,
                '<' => Key::Backspace,
                _ => Key::from_char(c).unwrap_or_else(|| panic!("no key for {c:?}")),
            };
            calculator.press(key);
        }
        calculator.display()
    }

    #[test]
    fn a_fresh_calculator_shows_zero() {
        assert_eq!(run(""), "0");
    }

    #[test]
    fn typing_digits_builds_a_number() {
        assert_eq!(run("123"), "123");
    }

    #[test]
    fn leading_zeros_are_not_kept() {
        assert_eq!(run("007"), "7");
    }

    #[test]
    fn a_point_starts_the_decimal_part() {
        assert_eq!(run("1.5"), "1.5");
    }

    #[test]
    fn a_leading_point_gets_a_zero_before_it() {
        assert_eq!(run("."), "0.");
    }

    #[test]
    fn a_second_point_is_ignored() {
        assert_eq!(run("1.2.3"), "1.23");
    }

    #[test]
    fn equals_applies_the_pending_operation() {
        assert_eq!(run("2+3="), "5");
    }

    #[test]
    fn operations_run_left_to_right_like_a_pocket_calculator() {
        assert_eq!(run("2+3*4="), "20");
    }

    #[test]
    fn an_operator_shows_the_running_total() {
        assert_eq!(run("2+3*"), "5");
    }

    #[test]
    fn a_digit_after_equals_starts_a_new_number() {
        assert_eq!(run("2+3=7"), "7");
    }

    #[test]
    fn a_digit_after_a_lone_equals_starts_a_new_number() {
        assert_eq!(run("5=3"), "3");
    }

    #[test]
    fn an_operator_after_equals_continues_from_the_result() {
        assert_eq!(run("2+3=*2="), "10");
    }

    #[test]
    fn a_second_operator_replaces_the_first() {
        assert_eq!(run("2+*3="), "6");
    }

    #[test]
    fn clear_resets_everything() {
        assert_eq!(run("2+3C4="), "4");
    }

    #[test]
    fn negate_toggles_the_sign_of_the_entry() {
        assert_eq!(run("5±"), "-5");
        assert_eq!(run("5±±"), "5");
    }

    #[test]
    fn negate_applies_to_a_result() {
        assert_eq!(run("2+3=±"), "-5");
    }

    #[test]
    fn percent_divides_the_current_value_by_one_hundred() {
        assert_eq!(run("50%"), "0.5");
        assert_eq!(run("200*10%="), "20");
    }

    #[test]
    fn a_digit_after_percent_starts_a_new_number() {
        assert_eq!(run("50%5"), "5");
        assert_eq!(run("0.00001%5"), "5");
        assert_eq!(run("999999999999*1000=%7"), "7");
    }

    #[test]
    fn backspace_does_not_edit_a_computed_value() {
        assert_eq!(run("0.00001%<"), "1e-7");
    }

    #[test]
    fn a_point_after_percent_starts_a_new_number() {
        assert_eq!(run("0.00001%.5"), "0.5");
    }

    #[test]
    fn backspace_removes_the_last_typed_character() {
        assert_eq!(run("123<"), "12");
        assert_eq!(run("1.<"), "1");
    }

    #[test]
    fn backspacing_everything_leaves_zero() {
        assert_eq!(run("7<"), "0");
        assert_eq!(run("7±<<"), "0");
    }

    #[test]
    fn backspace_never_leaves_a_negative_zero() {
        assert_eq!(run("0.5±<<"), "0");
    }

    #[test]
    fn dividing_by_zero_shows_an_error() {
        assert_eq!(run("5/0="), "Error");
    }

    #[test]
    fn only_clear_leaves_the_error_state() {
        assert_eq!(run("5/0=3+"), "Error");
        assert_eq!(run("5/0=C3"), "3");
    }

    #[test]
    fn results_hide_floating_point_noise() {
        assert_eq!(run(".1+.2="), "0.3");
    }

    #[test]
    fn results_are_rounded_to_twelve_significant_digits() {
        assert_eq!(run("1/3="), "0.333333333333");
        assert_eq!(run("2/3="), "0.666666666667");
    }

    #[test]
    fn zero_is_never_shown_as_negative() {
        assert_eq!(run("±"), "0");
    }

    #[test]
    fn a_typed_zero_cannot_be_negated() {
        assert_eq!(run("0±"), "0");
        assert_eq!(run("0±5"), "5");
    }

    #[test]
    fn huge_results_switch_to_scientific_notation() {
        assert_eq!(run("999999*999999="), "999998000001");
        assert_eq!(run("1000000*1000000="), "1e12");
        assert_eq!(run("123456*1000000000="), "1.23456e14");
    }

    #[test]
    fn tiny_results_switch_to_scientific_notation() {
        assert_eq!(run("1/1000000="), "0.000001");
        assert_eq!(run("1/10000000="), "1e-7");
    }

    #[test]
    fn typing_stops_at_twelve_digits() {
        assert_eq!(run("1234567890123"), "123456789012");
        assert_eq!(run("0.12345678901234"), "0.12345678901");
    }
}
