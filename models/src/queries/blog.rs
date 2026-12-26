use serde::Deserialize;
use utoipa::IntoParams;
use validator::Validate;

pub const DEFAULT_PER_PAGE: u64 = 20;

#[derive(Deserialize, Default, Validate, IntoParams)]
#[into_params(style = Form, parameter_in = Query)]
pub struct BlogQuery {
    #[param(nullable = true)]
    pub title: Option<String>,

    /// Starts at 1.
    #[param(nullable = true, minimum = 1)]
    #[validate(range(min = 1, max = 1_000_000))]
    pub page: Option<u64>,

    /// Upper bound so a single request cannot read the whole table.
    #[param(nullable = true, minimum = 1, maximum = 100)]
    #[validate(range(min = 1, max = 100))]
    pub per_page: Option<u64>,
}

impl BlogQuery {
    pub fn page(&self) -> u64 {
        self.page.unwrap_or(1)
    }

    pub fn per_page(&self) -> u64 {
        self.per_page.unwrap_or(DEFAULT_PER_PAGE)
    }
}
