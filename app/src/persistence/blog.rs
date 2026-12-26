use sea_orm::{
    ActiveModelTrait, ColumnTrait, DbConn, DbErr, EntityTrait, PaginatorTrait, QueryFilter,
    QueryOrder, Set,
};
use uuid::Uuid;

use models::{domains::blog, params::blog::CreateBlogParams, queries::blog::BlogQuery};

use crate::tenant::TenantId;

/// Returns one page of the tenant's blogs and the number of matches.
pub async fn search_blogs(
    db: &DbConn,
    tenant: TenantId,
    query: &BlogQuery,
) -> Result<(Vec<blog::Model>, u64), DbErr> {
    let paginator = blog::Entity::find()
        .filter(blog::Column::TenantId.eq(tenant.0))
        .filter(blog::Column::Title.contains(query.title.as_deref().unwrap_or_default()))
        // a stable order, so rows do not move between pages
        .order_by_asc(blog::Column::Id)
        .paginate(db, query.per_page());

    let total = paginator.num_items().await?;
    let blogs = paginator.fetch_page(query.page() - 1).await?;

    Ok((blogs, total))
}

pub async fn create_blog(
    db: &DbConn,
    tenant: TenantId,
    author_id: Uuid,
    params: CreateBlogParams,
) -> Result<blog::Model, DbErr> {
    blog::ActiveModel {
        tenant_id: Set(tenant.0),
        id: Set(Uuid::new_v4()),
        author_id: Set(author_id),
        title: Set(params.title),
        content: Set(params.content),
    }
    .insert(db)
    .await
}
