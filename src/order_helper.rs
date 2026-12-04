pub struct OrderBy<'q, DB>
where
    DB: sqlx::Database,
{
    query: &'q mut sqlx::QueryBuilder<DB>,
    has_order: bool,
}

impl<'q, DB> OrderBy<'q, DB>
where
    DB: sqlx::Database,
{
    pub fn new(query: &'q mut sqlx::QueryBuilder<DB>) -> Self {
        Self {
            query,
            has_order: false,
        }
    }

    pub fn add<F>(&mut self, f: F) -> &mut Self
    where
        for<'a> F: FnOnce(&'a mut sqlx::QueryBuilder<DB>) -> &'a mut sqlx::QueryBuilder<DB>,
    {
        if self.has_order {
            self.query.push(", ");
        } else {
            self.query.push(" ORDER BY ");
            self.has_order = true;
        }

        f(self.query);

        self
    }

    pub fn add_if<F>(&mut self, condition: bool, f: F) -> &mut Self
    where
        for<'a> F: FnOnce(&'a mut sqlx::QueryBuilder<DB>) -> &'a mut sqlx::QueryBuilder<DB>,
    {
        if condition {
            self.add(f);
        }

        self
    }
}
