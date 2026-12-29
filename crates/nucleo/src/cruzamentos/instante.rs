//! Comparação de datas sem inventar fuso: uma data sem ele é uma faixa de tempo.

use jiff::tz::{Offset, TimeZone};

use crate::Data;

/// Fusos vão de -12 a +14 horas.
const INCERTEZA: i64 = 14 * 3600;

/// O instante mais cedo e o mais tarde que a data pode ser, em segundos.
pub(super) fn faixa(data: Data) -> Option<(i64, i64)> {
    let em = |fuso: Offset| data.local.to_zoned(TimeZone::fixed(fuso)).ok().map(|z| z.timestamp().as_second());
    match data.fuso {
        Some(fuso) => em(fuso).map(|s| (s, s)),
        None => em(Offset::UTC).map(|s| (s - INCERTEZA, s + INCERTEZA)),
    }
}

/// `a` é anterior a `b` por mais que `margem` segundos, em qualquer interpretação.
/// Com `mesmo_relogio` (datas do mesmo programa no mesmo arquivo), duas sem fuso são
/// comparadas como estão escritas.
pub(super) fn antes(a: Data, b: Data, margem: i64, mesmo_relogio: bool) -> bool {
    let (a, b) = match (mesmo_relogio, a.fuso, b.fuso) {
        (true, None, None) => (Data { fuso: Some(Offset::UTC), ..a }, Data { fuso: Some(Offset::UTC), ..b }),
        _ => (a, b),
    };
    matches!((faixa(a), faixa(b)), (Some(a), Some(b)) if a.1.saturating_add(margem) < b.0)
}

#[cfg(test)]
mod testes {
    use jiff::civil::date;
    use jiff::tz::offset;

    use super::*;

    #[test]
    fn sem_fuso_vira_faixa() {
        let data = |hora, fuso| Data { local: date(2024, 3, 5).at(hora, 0, 0, 0), fuso };
        let sem = data(10, None);
        assert!(!antes(data(8, Some(offset(-3))), sem, 300, false));
        assert!(antes(data(8, None), sem, 300, true));
        assert!(!antes(data(8, None), sem, 300, false));
        assert!(antes(data(8, Some(offset(0))), data(9, Some(offset(0))), 300, false));
        // 08:00 em UTC-3 são 11:00 UTC: não é antes das 09:00 UTC.
        assert!(!antes(data(8, Some(offset(-3))), data(9, Some(offset(0))), 300, false));
    }
}
