use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;


#[derive(Debug, Serialize, Deserialize)]
pub struct FormatterNumbering {
    pub id: String,
    pub name: Option<String>,
    pub formatter: String,
    pub last_number: i32,
    pub last_year: Option<String>,
    pub last_month: Option<String>,
    pub last_day: Option<String>,
    pub number_length: i32,
    pub reset_at: Option<String>
}

#[derive(Debug, Clone)]
pub struct FormatterNumberingService {
    pool: MySqlPool,
}

impl FormatterNumberingService {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }


    pub async fn generate_number(&self, number_id: &str, custom_str: &str) -> Result<String, sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        let num = sqlx::query_as!(
            FormatterNumbering,
            r#"
            SELECT id, name, formatter, last_number, last_year, last_month, last_day, number_length, reset_at 
            FROM formatter_numbering 
            WHERE id = ? 
            FOR UPDATE
            "#,
            doc_id
        )
        .fetch_one(&mut *tx)
        .await?;


        let now = Local::now();
        let current_year = now.year().to_string();
        let current_month = format!("{:02}", now.month());
        let current_day = format!("{:02}", now.day());


        let mut next_number = num.last_number + 1;
        let mut should_reset = false;

        if let Some(reset_mode) = &num.reset_at {
            match reset_mode.as_str() {
                "y" => {
                    if num.last_year.as_deref() != Some(&current_year) {
                        should_reset = true;
                    }
                }
                "ym" => {
                    if num.last_year.as_deref() != Some(&current_year) || num.last_month.as_deref() != Some(&current_month) {
                        should_reset = true;
                    }
                }
                "d" => {
                     if num.last_year.as_deref() != Some(&current_year) || 
                        num.last_month.as_deref() != Some(&current_month) || 
                        num.last_day.as_deref() != Some(&current_day) {
                        should_reset = true;
                    }
                }
                _ => {}
            }
        }

        if should_reset {
            next_number = 1;
        }

        let formatted_number = Self::format_number(
            &num.formatter,
            next_number,
            num.number_length,
            &current_year,
            &current_month,
            &current_day,
        );

        sqlx::query!(
            r#"
            UPDATE formatter_numbering 
            SET last_number = ?, last_year = ?, last_month = ?, last_day = ?
            WHERE id = ?
            "#,
            next_number,
            current_year,
            current_month,
            current_day,
            doc_id
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(formatted_number)
    }


    fn format_number(
        formatter: &str,
        number: i32,
        length: i32,
        year: &str,
        month: &str,
        day: &str,
        custom_string: &str
    ) -> String {

        let n_str =  format!("{:0width$}", number, width = length as usize);

        let mut result = formatter.to_string();

        //year
        result = result.replace("yyyy", year);
        result = result.replace("yy", &year[2..]);

        //month
        result = result.replace("mm", month);

        //day 
        result = result.replace("dd", day);

        //cstm-string
        result = result.replace("{str}", custom_string);

        //number 
        if result.contains("{n}"){
            result.replace("{n}", &n_str);
        } else {
            if let Some(idx) = result.rfind("n") {
                result.replace_range(idx..idx+1, &n_str);
            }
        }

        result
    };
}