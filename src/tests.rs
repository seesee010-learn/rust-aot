use super::*;
mod calc_rotation {
    use super::*;

    #[test]
    fn left_rotation() {
        let c = Click {
            rotation: Motion::L,
            number: 10,
        };
        assert_eq!(c.calc_rotation(&50), 40);
    }

    #[test]
    fn right_rotation() {
        let c = Click {
            rotation: Motion::R,
            number: 10,
        };
        assert_eq!(c.calc_rotation(&50), 60);
    }
}
mod parse {
    use super::*;

    #[test]
    fn skip_empty_lines() {
        let input = "\n\n\nL13";
        let click = vec![Click {
            rotation: Motion::L,
            number: 13,
        }];
        assert_eq!(Click::parse(input.as_bytes()).unwrap(), click);
    }

    #[test]
    fn try_trim() {
        let input = " R13 ";
        let click = vec![Click {
            rotation: Motion::R,
            number: 13,
        }];
        assert_eq!(Click::parse(input.as_bytes()).unwrap(), click);
    }

    #[test]
    #[should_panic(expected = "Invalid number!")]
    fn build_number_together() {
        let input = "R 1  3 ";
        let click = vec![Click {
            rotation: Motion::R,
            number: 13,
        }];
        assert_eq!(Click::parse(input.as_bytes()).unwrap(), click);
    }

    #[test]
    fn invalid_input() {
        let input = "X12";
        assert!(Click::parse(input.as_bytes()).is_err());
    }

    #[test]
    fn return_empty() {
        let input = "\n";
        assert!(Click::parse(input.as_bytes()).unwrap().is_empty());
    }

    #[test]
    #[should_panic(expected = "Invalid number!")]
    fn number_too_high() {
        let input = "R99999999999999999999999999999999999999999999";
        let _ = Click::parse(input.as_bytes());
    }

    #[test]
    #[should_panic(expected = "Invalid number!")]
    fn number_too_low() {
        let input = "R-1";
        let _ = Click::parse(input.as_bytes());
    }
}
