use serde::Serialize;
use sqlx::SqlitePool;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetricsSummary {
    pub total_leads: i64,
    pub conversion_rate: f64,
    pub never_contacted_count: i64,
    pub contacts_this_week: i64,
    pub contacts_this_month: i64,
    pub status_breakdown: Vec<StatusCount>,
    pub monthly_new_leads: Vec<MonthlyCount>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct StatusCount {
    pub status: String,
    pub count: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyCount {
    pub month: String,
    pub count: i64,
}

pub async fn compute(pool: &SqlitePool) -> Result<MetricsSummary, sqlx::Error> {
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM leads")
        .fetch_one(pool)
        .await?;

    let converted: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM leads WHERE status = 'converted'")
            .fetch_one(pool)
            .await?;

    let conversion_rate = if total > 0 {
        (converted as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    let never_contacted_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM leads
         WHERE last_contacted IS NULL AND status NOT IN ('converted', 'lost')",
    )
    .fetch_one(pool)
    .await?;

    let contacts_this_week: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM leads
         WHERE julianday(last_contacted) >= julianday('now', '-7 days')",
    )
    .fetch_one(pool)
    .await?;

    let contacts_this_month: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM leads
         WHERE julianday(last_contacted) >= julianday('now', '-30 days')",
    )
    .fetch_one(pool)
    .await?;

    let status_breakdown: Vec<StatusCount> = sqlx::query_as(
        "SELECT status, COUNT(*) as count FROM leads
         GROUP BY status ORDER BY count DESC",
    )
    .fetch_all(pool)
    .await?;

    // Most recent 6 months with new leads, in ascending order so charts render left-to-right
    let monthly_new_leads: Vec<MonthlyCount> = sqlx::query_as(
        "SELECT month, count FROM (
             SELECT strftime('%Y-%m', created_at) as month, COUNT(*) as count
             FROM leads
             GROUP BY month
             ORDER BY month DESC
             LIMIT 6
         ) ORDER BY month ASC",
    )
    .fetch_all(pool)
    .await?;

    Ok(MetricsSummary {
        total_leads: total,
        conversion_rate,
        never_contacted_count,
        contacts_this_week,
        contacts_this_month,
        status_breakdown,
        monthly_new_leads,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn test_pool() -> SqlitePool {
        // One connection, because each in-memory connection is its own database.
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        crate::db::init_schema(&pool).await.unwrap();
        pool
    }

    async fn add(pool: &SqlitePool, id: &str, status: &str, created: &str, contacted_days: Option<i64>) {
        let contacted =
            contacted_days.map(|d| (chrono::Utc::now() - chrono::Duration::days(d)).to_rfc3339());
        sqlx::query(
            "INSERT INTO leads (id, name, status, last_contacted, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(id)
        .bind(status)
        .bind(contacted)
        .bind(created)
        .bind(created)
        .execute(pool)
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn empty_database_has_zero_conversion_rate() {
        let m = compute(&test_pool().await).await.unwrap();
        assert_eq!(m.total_leads, 0);
        assert_eq!(m.conversion_rate, 0.0);
    }

    #[tokio::test]
    async fn counts_conversions_and_recent_contacts() {
        let pool = test_pool().await;
        add(&pool, "a", "converted", "2026-01-05T00:00:00+00:00", Some(2)).await;
        add(&pool, "b", "contacted", "2026-01-06T00:00:00+00:00", Some(20)).await;
        add(&pool, "c", "contacted", "2026-01-07T00:00:00+00:00", Some(60)).await;
        add(&pool, "d", "new", "2026-01-08T00:00:00+00:00", None).await;

        let m = compute(&pool).await.unwrap();
        assert_eq!(m.conversion_rate, 25.0);
        assert_eq!(m.contacts_this_week, 1);
        assert_eq!(m.contacts_this_month, 2);
        assert_eq!(m.never_contacted_count, 1);
    }

    #[tokio::test]
    async fn monthly_counts_keep_the_latest_six_months() {
        let pool = test_pool().await;
        for month in 1..=8 {
            let created = format!("2026-{month:02}-10T00:00:00+00:00");
            add(&pool, &month.to_string(), "new", &created, None).await;
        }
        let m = compute(&pool).await.unwrap();
        let months: Vec<_> = m.monthly_new_leads.iter().map(|x| x.month.as_str()).collect();
        assert_eq!(months, ["2026-03", "2026-04", "2026-05", "2026-06", "2026-07", "2026-08"]);
    }
}
