//! Kiểm tra và định giá giỏ ở server (H-02): lỗi theo từng dòng, giá luôn tính lại từ menu hiệu lực (BR-01/02/08).
//! shortcut: chưa xét khung giờ của danh mục (chỉ của món), nâng cấp khi F/H cần.
use laravel::db;

use crate::services::effective_menu::{self, EffectiveItem};
use crate::services::opening_hours::parse_hm;

pub struct CartLine {
    pub item_id: i64,
    pub qty: i64,
    pub option_ids: Vec<i64>,
    /// Giá khách đã thấy (chưa gồm tùy chọn); lệch giá hiện hành thì báo `PriceChanged` (BR-02).
    pub seen_price: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineError {
    /// Món không còn trong menu chi nhánh (đã tắt/ẩn/xóa).
    Unavailable,
    /// BR-01: hết món.
    SoldOut,
    /// BR-02: giá đã đổi, khách cần xác nhận lại.
    PriceChanged {
        old: i64,
        new: i64,
    },
    /// BR-08: ngoài khung giờ bán.
    OutsideWindow {
        from: String,
        to: String,
    },
    /// Tùy chọn không thuộc món, đã hết, hoặc sai số lượng chọn của nhóm.
    InvalidOption,
    InvalidQty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PricedLine {
    pub item_id: i64,
    pub name: String,
    pub station: String,
    pub qty: i64,
    /// Giá một phần gồm cả phụ thu tùy chọn.
    pub unit_price: i64,
    pub line_total: i64,
    /// (id, tên, phụ thu) của tùy chọn đã chọn.
    pub options: Vec<(i64, String, i64)>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Quote {
    pub lines: Vec<Result<PricedLine, LineError>>,
    /// Tổng các dòng hợp lệ.
    pub total: i64,
}

impl Quote {
    pub fn is_ok(&self) -> bool {
        self.lines.iter().all(Result::is_ok)
    }
}

/// `now_min`: số phút trong ngày theo giờ VN. Khung giờ có bắt đầu > kết thúc là qua nửa đêm.
pub fn in_window(from: &str, to: &str, now_min: i64) -> bool {
    match (parse_hm(from), parse_hm(to)) {
        (Some(f), Some(t)) if f <= t => (f..t).contains(&now_min),
        (Some(f), Some(t)) => now_min >= f || now_min < t,
        _ => false,
    }
}

pub async fn price_cart(branch_id: i64, lines: &[CartLine], now_min: i64) -> laravel::Result<Quote> {
    let menu = effective_menu::for_branch(branch_id).await?;
    let mut out = Vec::with_capacity(lines.len());
    for l in lines {
        out.push(price_line(&menu, l, now_min).await?);
    }
    let total = out.iter().flatten().map(|p| p.line_total).sum();
    Ok(Quote { lines: out, total })
}

struct Opt {
    id: i64,
    group: i64,
    name: String,
    delta: i64,
    sold_out: bool,
}

async fn price_line(
    menu: &[EffectiveItem],
    l: &CartLine,
    now_min: i64,
) -> laravel::Result<Result<PricedLine, LineError>> {
    if !(1..=99).contains(&l.qty) {
        return Ok(Err(LineError::InvalidQty));
    }
    let Some(it) = menu.iter().find(|m| m.id == l.item_id) else {
        return Ok(Err(LineError::Unavailable));
    };
    if it.sold_out {
        return Ok(Err(LineError::SoldOut));
    }
    if let Some((from, to)) = &it.window
        && !in_window(from, to, now_min)
    {
        return Ok(Err(LineError::OutsideWindow {
            from: from.clone(),
            to: to.clone(),
        }));
    }
    let id = l.item_id;
    let rows = db::query!(
        "SELECT o.id, o.group_id, o.name, o.price_delta, o.sold_out, g.min_select, g.max_select \
         FROM item_option_groups i JOIN option_groups g ON g.id = i.group_id AND g.deleted_at IS NULL \
         JOIN options o ON o.group_id = g.id AND o.deleted_at IS NULL WHERE i.item_id = {id}"
    )
    .select()
    .await?;
    let mut avail = Vec::new();
    let mut groups: Vec<(i64, i64, i64)> = Vec::new();
    for r in &rows {
        let group: i64 = r.try_get("group_id")?;
        avail.push(Opt {
            id: r.try_get("id")?,
            group,
            name: r.try_get("name")?,
            delta: r.try_get("price_delta")?,
            sold_out: r.try_get::<i64>("sold_out")? != 0,
        });
        if !groups.iter().any(|g| g.0 == group) {
            groups.push((group, r.try_get("min_select")?, r.try_get("max_select")?));
        }
    }
    let mut chosen: Vec<&Opt> = Vec::new();
    for oid in &l.option_ids {
        match avail.iter().find(|a| a.id == *oid) {
            Some(a) if !a.sold_out && !chosen.iter().any(|c| c.id == *oid) => chosen.push(a),
            _ => return Ok(Err(LineError::InvalidOption)),
        }
    }
    for (g, min, max) in &groups {
        let n = chosen.iter().filter(|c| c.group == *g).count() as i64;
        if n < *min || n > *max {
            return Ok(Err(LineError::InvalidOption));
        }
    }
    if let Some(seen) = l.seen_price
        && seen != it.price
    {
        return Ok(Err(LineError::PriceChanged {
            old: seen,
            new: it.price,
        }));
    }
    let unit_price = it.price + chosen.iter().map(|c| c.delta).sum::<i64>();
    Ok(Ok(PricedLine {
        item_id: id,
        name: it.name.clone(),
        station: it.station.clone(),
        qty: l.qty,
        unit_price,
        line_total: unit_price * l.qty,
        options: chosen.iter().map(|c| (c.id, c.name.clone(), c.delta)).collect(),
    }))
}

#[cfg(test)]
mod tests {
    use super::in_window;

    #[test]
    fn khung_gio() {
        assert!(in_window("06:00", "10:00", 360) && !in_window("06:00", "10:00", 600));
        assert!(
            in_window("22:00", "02:00", 60) && in_window("22:00", "02:00", 1400) && !in_window("22:00", "02:00", 720)
        );
    }
}
