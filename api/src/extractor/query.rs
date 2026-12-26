use axum::extract::{rejection::QueryRejection, FromRequest, FromRequestParts, Request};
use validator::Validate;

/// `axum::extract::Query` that [`Valid`](super::Valid) can check.
pub struct Query<T>(pub T);

impl<S, T> FromRequest<S> for Query<T>
where
    S: Send + Sync,
    axum::extract::Query<T>: FromRequestParts<S, Rejection = QueryRejection>,
{
    type Rejection = QueryRejection;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let (mut parts, _) = req.into_parts();
        let query = axum::extract::Query::<T>::from_request_parts(&mut parts, state).await?;
        Ok(Query(query.0))
    }
}

impl<T: Validate> Validate for Query<T> {
    fn validate(&self) -> Result<(), validator::ValidationErrors> {
        self.0.validate()
    }
}
