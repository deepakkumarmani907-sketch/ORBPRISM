//! Lightweight built-in festivals and government holidays for the calendar.
//! Zero network calls and zero extra disk files.
use crate::date::Date;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HolidayKind {
    /// Highlighted in a distinct colour on the calendar.
    Government,
    /// Looks normal until hovered, then reveals its name and rises slightly higher.
    Festival,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Holiday {
    pub name: &'static str,
    pub kind: HolidayKind,
}

/// Fixed annual government holidays and festivals (month, day, name, kind).
const FIXED: &[(u8, u8, &str, HolidayKind)] = &[
    (1, 1, "New Year's Day", HolidayKind::Government),
    (1, 14, "Makar Sankranti / Pongal", HolidayKind::Festival),
    (1, 26, "Republic Day", HolidayKind::Government),
    (2, 14, "Valentine's Day", HolidayKind::Festival),
    (3, 8, "International Women's Day", HolidayKind::Festival),
    (4, 14, "Ambedkar Jayanti", HolidayKind::Government),
    (5, 1, "Labour Day / May Day", HolidayKind::Government),
    (8, 15, "Independence Day", HolidayKind::Government),
    (10, 2, "Gandhi Jayanti", HolidayKind::Government),
    (10, 31, "Halloween", HolidayKind::Festival),
    (12, 25, "Christmas Day", HolidayKind::Government),
    (12, 31, "New Year's Eve", HolidayKind::Festival),
];

/// Movable major holidays and festivals for 2025–2028 (year, month, day, name, kind).
const MOVABLE: &[(i32, u8, u8, &str, HolidayKind)] = &[
    // 2025
    (2025, 3, 14, "Holi", HolidayKind::Festival),
    (2025, 3, 31, "Eid al-Fitr", HolidayKind::Government),
    (2025, 4, 18, "Good Friday", HolidayKind::Government),
    (2025, 4, 20, "Easter", HolidayKind::Festival),
    (2025, 10, 20, "Diwali", HolidayKind::Government),
    (2025, 11, 27, "Thanksgiving", HolidayKind::Government),
    // 2026
    (2026, 2, 15, "Maha Shivaratri", HolidayKind::Festival),
    (2026, 3, 4, "Holi", HolidayKind::Festival),
    (2026, 3, 21, "Eid al-Fitr", HolidayKind::Government),
    (2026, 4, 3, "Good Friday", HolidayKind::Government),
    (2026, 4, 5, "Easter", HolidayKind::Festival),
    (2026, 5, 27, "Eid al-Adha", HolidayKind::Government),
    (2026, 8, 28, "Raksha Bandhan", HolidayKind::Festival),
    (2026, 9, 4, "Janmashtami", HolidayKind::Festival),
    (2026, 9, 14, "Ganesh Chaturthi", HolidayKind::Festival),
    (2026, 10, 20, "Dussehra", HolidayKind::Government),
    (2026, 11, 8, "Diwali", HolidayKind::Government),
    (2026, 11, 26, "Thanksgiving", HolidayKind::Government),
    // 2027
    (2027, 3, 6, "Maha Shivaratri", HolidayKind::Festival),
    (2027, 3, 10, "Eid al-Fitr", HolidayKind::Government),
    (2027, 3, 22, "Holi", HolidayKind::Festival),
    (2027, 3, 26, "Good Friday", HolidayKind::Government),
    (2027, 3, 28, "Easter", HolidayKind::Festival),
    (2027, 5, 17, "Eid al-Adha", HolidayKind::Government),
    (2027, 8, 17, "Raksha Bandhan", HolidayKind::Festival),
    (2027, 8, 25, "Janmashtami", HolidayKind::Festival),
    (2027, 9, 4, "Ganesh Chaturthi", HolidayKind::Festival),
    (2027, 10, 9, "Dussehra", HolidayKind::Government),
    (2027, 10, 29, "Diwali", HolidayKind::Government),
    (2027, 11, 25, "Thanksgiving", HolidayKind::Government),
    // 2028
    (2028, 2, 26, "Eid al-Fitr", HolidayKind::Government),
    (2028, 3, 11, "Holi", HolidayKind::Festival),
    (2028, 4, 14, "Good Friday", HolidayKind::Government),
    (2028, 4, 16, "Easter", HolidayKind::Festival),
    (2028, 10, 17, "Diwali", HolidayKind::Government),
    (2028, 11, 23, "Thanksgiving", HolidayKind::Government),
];

/// Look up any built-in government holiday or festival on `d`.
pub fn on(d: Date) -> Option<Holiday> {
    if let Some((_, _, _, name, kind)) = MOVABLE.iter().find(|x| x.0 == d.y && x.1 == d.m && x.2 == d.d) {
        return Some(Holiday { name, kind: *kind });
    }
    FIXED.iter().find(|x| x.0 == d.m && x.1 == d.d).map(|x| Holiday { name: x.2, kind: x.3 })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_government_holidays_and_festivals() {
        assert_eq!(on(Date::new(2026, 12, 25)), Some(Holiday { name: "Christmas Day", kind: HolidayKind::Government }));
        assert_eq!(on(Date::new(2026, 3, 4)), Some(Holiday { name: "Holi", kind: HolidayKind::Festival }));
        assert_eq!(on(Date::new(2026, 11, 8)), Some(Holiday { name: "Diwali", kind: HolidayKind::Government }));
        assert_eq!(on(Date::new(2026, 7, 12)), None);
    }
}
