use sqlx::{Encode, Postgres, QueryBuilder, Type};

#[derive(Debug, Copy, Clone)]
pub enum PgQueryType {
    Plain,
    WebSearch,
    Phrase,
    Raw,
}

type EqBinder = Box<dyn for<'q> Fn(&mut QueryBuilder<Postgres>) + Send + Sync>;

pub struct ExistsB<'a> {
    pub sql: &'a str,
    pub push_condition: Box<dyn Fn(&mut QueryBuilder<Postgres>) + Send + Sync + 'a>,
}

pub struct SearchQuery<'a> {
    pub select: &'a str,
    pub from: &'a str,

    pub distinct: Option<(&'a str, &'a [(&'a str, &'a str)])>,

    pub ilike: Vec<(&'a str, Option<&'a str>)>,
    pub ilike_or: Vec<(&'a str, Vec<&'a str>)>,

    pub eq: Vec<(&'a str, EqBinder)>,
    pub eq_or: Vec<Vec<(&'a str, EqBinder)>>,
    pub eq_any: Vec<(&'a str, Vec<EqBinder>)>,
    pub null_check: Vec<(&'a str, bool)>,

    pub exists: Vec<(Option<bool>, &'a str)>,
    pub exists_b: Vec<ExistsB<'a>>,

    pub where_true: bool,

    pub search: Option<&'a str>,
    pub search_columns: Vec<&'a str>,
    pub vector_search: Option<(&'a str, PgQueryType, &'a str, EqBinder)>,

    pub normalized_search: Option<&'a str>,
    pub normalized_columns: Vec<&'a str>,
    pub normalized_exists: Vec<NormalizedExists<'a>>,
    // pub normalized_exists_b: Vec<NormalizedExistsB<'a>>,
    pub order: &'a str,
    pub limit: i64,
    pub offset: Option<i64>,
}

pub struct NormalizedExists<'a> {
    pub from: &'a str,
    pub condition: &'a str,
    pub columns: Vec<&'a str>,
}

// pub struct NormalizedExistsB<'a> {
//     from: &'a str,
//     columns: Vec<&'a str>,
//     push_condition: Box<dyn Fn(&mut QueryBuilder<Postgres>) + 'a>,
// }

impl<'a> SearchQuery<'a> {
    pub fn new(select: &'a str, from: &'a str) -> Self {
        Self {
            select,
            from,
            distinct: None,
            ilike: Vec::new(),
            ilike_or: vec![],
            eq: Vec::new(),
            exists: Vec::new(),
            exists_b: vec![],
            where_true: false,
            search: None,
            search_columns: Vec::new(),
            vector_search: None,
            normalized_search: None,
            normalized_columns: Vec::new(),
            normalized_exists: Vec::new(),
            null_check: Vec::new(),
            // normalized_exists_b: vec![],
            order: "",
            limit: 50,
            offset: None,
            eq_or: vec![],
            eq_any: vec![],
        }
    }

    /// Only show by unique rows, allowed is the allowed columns a user can provide
    pub fn distinct(mut self, column: &'a str, allowed: &'a [(&'a str, &'a str)]) -> Self {
        self.distinct = Some((column, allowed));
        self
    }

    /// Performs postgres ilike on column with value
    pub fn ilike(mut self, column: &'a str, value: Option<&'a str>) -> Self {
        self.ilike.push((column, value));
        self
    }

    pub fn vector_search<T>(
        mut self,
        column: &'a str,
        t: PgQueryType,
        mode: &'a str,
        value: Option<T>,
    ) -> Self
    where
        T: for<'q> Encode<'q, Postgres> + Type<Postgres> + Clone + Send + Sync + 'static,
    {
        if let Some(value) = value {
            self.vector_search = Some((
                column,
                t,
                mode,
                Box::new(move |builder| {
                    builder.push_bind(value.clone());
                }),
            ))
        }

        self
    }

    /// Same as ilike but it allows multiple columns to be searched
    pub fn ilike_or(
        mut self,
        value: Option<&'a str>,
        columns: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        if let Some(value) = value {
            self.ilike_or.push((value, columns.into_iter().collect()));
        }

        self
    }

    /// Adds multiple ilike_or's
    pub fn ilike_or_many(
        mut self,
        values: Option<Vec<&'a str>>,
        columns: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        if let None = values {
            return self;
        }

        let columns: Vec<&'a str> = columns.into_iter().collect();

        for value in values.into_iter().flatten() {
            self.ilike_or.push((value, columns.clone()));
        }

        self
    }

    /// Performs eq check on column with value
    pub fn eq<T>(mut self, column: &'a str, value: Option<T>) -> Self
    where
        T: for<'q> Encode<'q, Postgres> + Type<Postgres> + Clone + Send + Sync + 'static,
    {
        if let Some(value) = value {
            self.eq.push((
                column,
                Box::new(move |builder| {
                    builder.push_bind(value.clone());
                }),
            ));
        }

        self
    }

    /// Same as eq but for multiple columns, true if one matches
    pub fn eq_or<T>(mut self, value: Option<T>, columns: &'a [&'a str]) -> Self
    where
        T: for<'q> Encode<'q, Postgres> + Type<Postgres> + Clone + Send + Sync + 'static,
    {
        if let Some(value) = value {
            self.eq_or.push(
                columns
                    .iter()
                    .map(|column| {
                        let value = value.clone();

                        (
                            *column,
                            Box::new(move |builder: &mut QueryBuilder<Postgres>| {
                                builder.push_bind(value.clone());
                            }) as EqBinder,
                        )
                    })
                    .collect(),
            );
        }

        self
    }

    /// Reverse of eq_or, if any values match the column, it's true
    pub fn eq_any<T>(mut self, column: &'a str, values: Option<Vec<T>>) -> Self
    where
        T: for<'q> Encode<'q, Postgres> + Type<Postgres> + Clone + Send + Sync + 'static,
    {
        if let Some(values) = values {
            if !values.is_empty() {
                self.eq_any.push((
                    column,
                    values
                        .into_iter()
                        .map(|value| {
                            Box::new(move |builder: &mut QueryBuilder<Postgres>| {
                                builder.push_bind(value.clone());
                            }) as EqBinder
                        })
                        .collect(),
                ));
            }
        }

        self
    }

    pub fn where_true(mut self, v: bool) -> Self {
        self.where_true = v;
        self
    }

    /// Checks for null values, value = true, IS NOT NULL, value = false IS NULL
    pub fn exists(mut self, value: Option<bool>, sql: &'a str) -> Self {
        self.exists.push((value, sql));
        self
    }

    pub fn exists_b(
        mut self,
        do_it: bool,
        sql: &'a str,
        push_condition: impl Fn(&mut QueryBuilder<Postgres>) + Send + Sync + 'a,
    ) -> Self {
        if !do_it {
            return self;
        }
        self.exists_b.push(ExistsB {
            sql,
            push_condition: Box::new(push_condition),
        });
        self
    }

    /// Searches multiple columns using ILIKE
    pub fn search(
        mut self,
        value: Option<&'a str>,
        columns: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        self.search = value;
        self.search_columns = columns.into_iter().collect();
        self
    }

    pub fn null_check(mut self, add: bool, column: &'a str, value: bool) -> Self {
        if add == false {
            return self;
        }

        self.null_check.push((column, value));
        self
    }

    /// Searches columns using the normalized search value.
    pub fn normalized_search(
        mut self,
        value: Option<&'a str>,
        columns: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        self.normalized_search = value;
        self.normalized_columns = columns.into_iter().collect();
        self
    }

    /// Adds a correlated EXISTS search to normalized search.
    pub fn normalized_exists(
        mut self,
        from: &'a str,
        condition: &'a str,
        columns: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        self.normalized_exists.push(NormalizedExists {
            from,
            condition,
            columns: columns.into_iter().collect(),
        });
        self
    }

    // pub fn normalized_exists_b(
    //     mut self,
    //     from: &'a str,
    //     columns: impl IntoIterator<Item = &'a str>,
    //     push_condition: impl Fn(&mut QueryBuilder<Postgres>) + 'a,
    // ) -> Self {
    //     self.normalized_exists_b.push(NormalizedExistsB {
    //         from,
    //         columns: columns.into_iter().collect(),
    //         push_condition: Box::new(push_condition),
    //     });
    //     self
    // }

    /// Adds an SQL order statement
    pub fn order(mut self, order: &'a str) -> Self {
        self.order = order;
        self
    }

    /// Adds an SQL limit statement
    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = limit;
        self
    }

    /// Adds an SQL offset statement
    pub fn offset(mut self, offset: Option<i64>) -> Self {
        self.offset = offset;
        self
    }
}

pub fn search_query(
    builder: &mut QueryBuilder<Postgres>,
    query: &SearchQuery<'_>,
) -> sqlx::Result<()> {
    // Resolve DISTINCT ON column.
    let distinct_column = if let Some((unique, allowed)) = query.distinct {
        Some(
            allowed
                .iter()
                .find(|(name, _)| *name == unique)
                .map(|(_, column)| *column)
                .ok_or_else(|| {
                    sqlx::Error::Protocol(format!("Invalid DISTINCT ON column: {unique}"))
                })?,
        )
    } else {
        None
    };

    builder.push("SELECT ");

    if let Some(column) = distinct_column {
        builder.push("DISTINCT ON (").push(column).push(") ");
    }

    builder.push(query.select).push(query.from);

    // if query.where_true {
    //     builder.push(" WHERE TRUE ");
    // } else {
    //     builder.push(" WHERE ");
    // }

    // ILIKE filters.
    for (column, value) in &query.ilike {
        if let Some(value) = value {
            builder
                .push(" AND ")
                .push(*column)
                .push(" ILIKE ")
                .push_bind(format!("%{value}%"));
        }
    }

    // ILIKE OR filters.
    for (value, columns) in &query.ilike_or {
        if columns.is_empty() {
            continue;
        }

        builder.push(" AND (");

        for (index, column) in columns.iter().enumerate() {
            if index > 0 {
                builder.push(" OR ");
            }

            builder
                .push(*column)
                .push(" ILIKE ")
                .push_bind(format!("%{value}%"));
        }

        builder.push(")");
    }

    // VECTOR SEARCH filter.
    if let Some((col, t, mode, binder)) = &query.vector_search {
        let function = match t {
            PgQueryType::Plain => "plainto_tsquery",
            PgQueryType::WebSearch => "websearch_to_tsquery",
            PgQueryType::Phrase => "phraseto_tsquery",
            PgQueryType::Raw => "to_tsquery",
        };

        builder
            .push(" AND ")
            .push(*col)
            .push(" @@ ")
            .push(function)
            .push("(")
            .push_bind(*mode)
            .push("::regconfig, ");

        binder(builder);

        builder.push(")");
    }

    // NOT NULL filters.
    for (column, value) in &query.null_check {
        builder
            .push(" AND ")
            .push(*column)
            .push(if *value { " IS NOT NULL" } else { " IS NULL" });
    }

    // Equality filters.
    for (column, bind) in &query.eq {
        builder.push(" AND ").push(*column).push(" = ");

        bind(builder);
    }

    // Equality OR filters.
    for group in &query.eq_or {
        if group.is_empty() {
            continue;
        }

        builder.push(" AND (");

        for (index, (column, bind)) in group.iter().enumerate() {
            if index > 0 {
                builder.push(" OR ");
            }

            builder.push(*column).push(" = ");

            bind(builder);
        }

        builder.push(")");
    }

    for (column, values) in &query.eq_any {
        if values.is_empty() {
            continue;
        }

        builder.push(" AND (");

        for (index, bind) in values.iter().enumerate() {
            if index > 0 {
                builder.push(" OR ");
            }

            builder.push(*column).push(" = ");

            bind(builder);
        }

        builder.push(")");
    }

    // EXISTS filters.
    for (value, sql) in &query.exists {
        if let Some(value) = value {
            builder
                .push(if *value {
                    " AND EXISTS ("
                } else {
                    " AND NOT EXISTS ("
                })
                .push(*sql)
                .push(")");
        }
    }

    // Parameterised EXISTS filters.
    for exists in &query.exists_b {
        builder.push(" AND EXISTS (").push(exists.sql);

        (exists.push_condition)(builder);

        builder.push(")");
    }

    // Regular multi-column search.
    if let Some(search) = query.search {
        push_search_columns(builder, search, &query.search_columns);
    }

    // Normalized multi-column search.
    if let Some(search) = query.normalized_search {
        push_search_columns(builder, search, &query.normalized_columns);

        // Search related tables through correlated EXISTS.
        for exists in &query.normalized_exists {
            if exists.columns.is_empty() {
                continue;
            }

            builder
                .push(" AND EXISTS (SELECT 1 ")
                .push(exists.from)
                .push(" WHERE ")
                .push(exists.condition)
                .push(" AND (");

            push_search_conditions(builder, search, &exists.columns);

            builder.push("))");
        }

        // Parameterised correlated EXISTS.
        // for exists in &query.normalized_exists_b {
        //     if exists.columns.is_empty() {
        //         continue;
        //     }
        //
        //     builder
        //         .push(" AND EXISTS (SELECT 1 ")
        //         .push(exists.from)
        //         .push(" WHERE ");
        //
        //     (exists.push_condition)(builder);
        //
        //     builder.push(" AND (");
        //
        //     push_search_conditions(
        //         builder,
        //         search,
        //         &exists.columns,
        //     );
        //
        //     builder.push("))");
        // }
    }

    // ORDER BY.
    if distinct_column.is_some() || !query.order.is_empty() {
        builder.push(" ORDER BY ");

        if let Some(column) = distinct_column {
            builder.push(column);

            if !query.order.is_empty() {
                builder.push(", ");
            }
        }

        if !query.order.is_empty() {
            builder.push(query.order);
        }
    }

    builder.push(" LIMIT ").push_bind(query.limit);

    if let Some(offset) = query.offset {
        builder.push(" OFFSET ").push_bind(offset);
    }

    Ok(())
}

/// Adds a parenthesized OR search across multiple columns.
fn push_search_columns(builder: &mut QueryBuilder<Postgres>, search: &str, columns: &[&str]) {
    if columns.is_empty() {
        return;
    }

    builder.push(" AND (");

    push_search_conditions(builder, search, columns);

    builder.push(")");
}

/// Adds column ILIKE conditions without surrounding parentheses.
fn push_search_conditions(builder: &mut QueryBuilder<Postgres>, search: &str, columns: &[&str]) {
    for (index, column) in columns.iter().enumerate() {
        if index > 0 {
            builder.push(" OR ");
        }

        builder
            .push(*column)
            .push(" ILIKE ")
            .push_bind(format!("%{search}%"));
    }
}
