# Test case N-14 (app/fe/src/__tests__/format.spec.ts)

| Input | Expected | Actual | Kết quả |
|---|---|---|---|
| formatVnd(45000) | "45.000 đ" | "45.000 đ" | PASS |
| formatVnd(0) / 1250000 / -5000 / 1234.6 | "0 đ" / "1.250.000 đ" / "-5.000 đ" / "1.235 đ" | khớp | PASS |
| formatVnd(null/NaN/'abc') | "—" | "—" | PASS |
| formatTime("06:00") / "18:30" / "2026-12-04T23:00:00Z" | "6:00" / "18:30" / "6:00" | khớp | PASS |
| formatDate("2026-12-04T20:00:00Z") | "05/12/2026" | khớp | PASS |
| formatDateTime("2026-12-05T11:30:00Z") | "18:30 05/12/2026" | khớp | PASS |
| formatTimeRange("06:00","10:00") / formatSellFrom("06:00") | "6:00–10:00" / "Bán từ 6:00" | khớp | PASS |

Log: test-output.txt (16/16 pass), build-output.txt (build exit 0), lint-output.txt (lint exit 0).
