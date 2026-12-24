//! Translated from pi-web components/PasswordIcons.tsx (icon core).

pub const PASSWORD_ICONS_COMPONENT: &str = "PasswordIcons";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn password_icons_matches_source() {
        assert_eq!(PASSWORD_ICONS_COMPONENT, "PasswordIcons");
    }
}

pub const PASSWORD_ICON_DEFAULT_SIZE: f32 = 16.0;
pub const PASSWORD_ICON_STROKE: f32 = 2.0;
pub fn password_icon_paths(shown:bool)->&'static [&'static str]{
    if shown {
        &["M17.94 17.94A10.94 10.94 0 0 1 12 20C7 20 2.73 16.89 1 12a18.45 18.45 0 0 1 5.06-6.94",
          "M9.9 4.24A10.94 10.94 0 0 1 12 4c5 0 9.27 3.11 11 8a18.5 18.5 0 0 1-2.16 3.19",
          "M14.12 14.12A3 3 0 0 1 9.88 9.88",
          "M1 1l22 22"]
    } else {
        &["M1 12s4-8 11-8 11 8 11 8-4 8-11 8S1 12 1 12Z"]
    }
}
pub const EYE_CIRCLE: (f32,f32,f32) = (12.0,12.0,3.0);
#[cfg(test)]
mod password_icons_extra_tests {
    use super::*;
    #[test]
    fn eye_and_eye_off_paths() {
        assert_eq!(password_icon_paths(false).len(),1);
        assert_eq!(password_icon_paths(true).len(),4);
        assert_eq!(password_icon_paths(true)[3],"M1 1l22 22");
    }
}
