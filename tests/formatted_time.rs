// Formatted Time packets (ID 22) with the field ranges in the ANPP docs:
// year_day 0-365, month 0-11, month_day 1-31, week_day 0-6 (0 = Sunday).
use liban::packet::PacketId;
use liban::parser::parse_datagram;
use liban::protocol::AnppProtocol;

fn is_leap(year: u16) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[test]
fn formatted_time_month_is_zero_based() {
    let mut unix_day: i64 = 19723; // 2024-01-01
    for year in 2024u16..=2027 {
        let feb = if is_leap(year) { 29 } else { 28 };
        let month_lens = [31u8, feb, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        let mut year_day = 0u16;
        for (month, len) in month_lens.iter().enumerate() {
            for month_day in 1..=*len {
                let week_day = ((unix_day + 4) % 7) as u8;
                let mut payload = Vec::new();
                payload.extend(250_000u32.to_le_bytes());
                payload.extend(year.to_le_bytes());
                payload.extend(year_day.to_le_bytes());
                payload.extend([month as u8, month_day, week_day, 12, 34, 56]);
                let frame = AnppProtocol::get_packet_bytes(PacketId::new(22), &payload).unwrap();
                let packet = parse_datagram(&frame).expect("frame parses");

                let seconds = (unix_day * 86_400 + 12 * 3_600 + 34 * 60 + 56) as u32;
                assert_eq!(
                    packet.timestamp(),
                    Some((seconds, 250_000)),
                    "{year} month {month} day {month_day}"
                );
                unix_day += 1;
                year_day += 1;
            }
        }
    }
}
