use chrono::NaiveDateTime;
use serde_json::Value;
use sqlx::PgPool;

use bins_domain::{
    bin::{Bin, BinDraft, BinReader, BinSearchQuery, BinSnapshot, BinView, BinWriter},
    values::{BinDepth, BinNumber, BinVolume},
};
use domain::{
    Id, IdSliceExt, RawId, RepositoryError,
    sensor::SensorId,
    shared::{
        coordinates::Coordinate,
        pagination::{Page, Pagination, SearchPage},
        provenance::Provenance,
    },
};
use module_kit::list::{AppliedFilters, ListSpec, Predicate};

use crate::service::bin_service::BinSearch;

pub struct PgBinRepository {
    pool: PgPool,
}

impl PgBinRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct BinViewRow {
    id: RawId,
    number: String,
    latitude: f64,
    longitude: f64,
    volume_liters: f64,
    depth_cm: i32,
    organization_id: RawId,
    provider: Option<String>,
    additional_informations: Option<Value>,
    sensor_id: Option<String>,
    updated_at: NaiveDateTime,
}

const VIEW_COLUMNS: &str = "b.id, b.number, b.latitude, b.longitude, b.volume_liters, b.depth_cm, \
     b.organization_id, b.provider, b.additional_informations, sa.sensor_id, b.updated_at";

impl TryFrom<BinViewRow> for BinView {
    type Error = RepositoryError;

    fn try_from(row: BinViewRow) -> Result<Self, Self::Error> {
        let id = Id::<Bin>::new(row.id);
        let created_at = id
            .created_at()
            .ok_or_else(|| RepositoryError::DataIntegrity("bins.id is not a uuid v7".into()))?;
        Ok(Self {
            id,
            number: BinNumber::new(row.number)?,
            coordinate: Coordinate::new(row.latitude, row.longitude)?,
            volume: BinVolume::new(row.volume_liters)?,
            depth: BinDepth::new(i64::from(row.depth_cm))?,
            organization_id: Id::new(row.organization_id),
            provenance: Provenance::reconstitute(row.provider, row.additional_informations),
            sensor_id: row.sensor_id.map(SensorId::new).transpose()?,
            created_at,
            updated_at: row.updated_at.and_utc(),
        })
    }
}

fn reconstitute(snap: BinSnapshot) -> Result<Bin, RepositoryError> {
    Ok(Bin::reconstitute(snap)?)
}

#[async_trait::async_trait]
impl BinReader for PgBinRepository {
    #[tracing::instrument(level = "trace", skip_all)]
    async fn by_id(&self, id: Id<Bin>) -> Result<Bin, RepositoryError> {
        let snap = sqlx::query_as!(
            BinSnapshot,
            r#"SELECT id, number, latitude, longitude, volume_liters, depth_cm, organization_id,
                      provider, additional_informations
            FROM bins WHERE id = $1"#,
            id.value()
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(RepositoryError::NotFound)?;

        reconstitute(snap)
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn by_ids(&self, ids: &[Id<Bin>]) -> Result<Vec<Bin>, RepositoryError> {
        let snaps = sqlx::query_as!(
            BinSnapshot,
            r#"SELECT id, number, latitude, longitude, volume_liters, depth_cm, organization_id,
                      provider, additional_informations
            FROM bins WHERE id = ANY($1::uuid[])"#,
            &ids.to_values()
        )
        .fetch_all(&self.pool)
        .await?;

        snaps.into_iter().map(reconstitute).collect()
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn view_by_id(&self, id: Id<Bin>) -> Result<BinView, RepositoryError> {
        let row = sqlx::query_as!(
            BinViewRow,
            r#"SELECT b.id, b.number, b.latitude, b.longitude, b.volume_liters, b.depth_cm,
                      b.organization_id, b.provider, b.additional_informations,
                      sa.sensor_id AS "sensor_id?", b.updated_at
            FROM bins b
            LEFT JOIN sensor_attachments sa
                   ON sa.module_key = 'bins' AND sa.target_kind = 'bin' AND sa.target_id = b.id
            WHERE b.id = $1"#,
            id.value()
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(RepositoryError::NotFound)?;

        row.try_into()
    }
}

#[async_trait::async_trait]
impl BinSearch for PgBinRepository {
    /// Organization scope bounds the unfiltered total; number and contributed
    /// filters narrow it.
    #[tracing::instrument(level = "trace", skip_all)]
    async fn view_search(
        &self,
        query: BinSearchQuery,
        orgs: Vec<RawId>,
        filters: AppliedFilters,
        pagination: Pagination,
    ) -> Result<SearchPage<BinView>, RepositoryError> {
        if orgs.is_empty() {
            return Ok(SearchPage {
                page: Page {
                    items: Vec::new(),
                    total: 0,
                },
                total_unfiltered: 0,
            });
        }
        let found = ListSpec::new("bins b", "b.id")
            .projection_join(
                "LEFT JOIN sensor_attachments sa \
                 ON sa.module_key = 'bins' AND sa.target_kind = 'bin' AND sa.target_id = b.id",
            )
            .scope(Predicate::any_of("b.organization_id", orgs))
            .filter(Predicate::text_search(&["b.number"], query.number))
            .contributed("b.id", "b.organization_id", filters)
            .tiebreak("b.number")
            .page(pagination)
            .fetch::<BinViewRow>(&self.pool, VIEW_COLUMNS)
            .await?;
        Ok(SearchPage {
            page: Page {
                items: found
                    .page
                    .items
                    .into_iter()
                    .map(TryInto::try_into)
                    .collect::<Result<_, _>>()?,
                total: found.page.total,
            },
            total_unfiltered: found.total_unfiltered,
        })
    }
}

#[async_trait::async_trait]
impl BinWriter for PgBinRepository {
    #[tracing::instrument(level = "trace", skip_all)]
    async fn save_new(&self, draft: BinDraft) -> Result<Bin, RepositoryError> {
        let id = Id::<Bin>::new_v7();
        sqlx::query!(
            r#"INSERT INTO bins (id, number, latitude, longitude, geometry,
                                 volume_liters, depth_cm, organization_id,
                                 provider, additional_informations)
            VALUES ($1, $2, $3, $4, ST_SetSRID(ST_MakePoint($4, $3), 4326),
                    $5, $6, $7, $8, $9)"#,
            id.value(),
            draft.number.as_str(),
            draft.coordinate.latitude(),
            draft.coordinate.longitude(),
            draft.volume.liters(),
            draft.depth.centimeters() as i32,
            draft.organization_id.value(),
            draft.provenance.provider().map(|p| p.as_str().to_owned()),
            draft.provenance.additional_info().cloned(),
        )
        .execute(&self.pool)
        .await?;

        self.by_id(id).await
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn save(&self, bin: &Bin) -> Result<(), RepositoryError> {
        let result = sqlx::query!(
            r#"UPDATE bins SET
                number = $2,
                latitude = $3,
                longitude = $4,
                geometry = ST_SetSRID(ST_MakePoint($4, $3), 4326),
                volume_liters = $5,
                depth_cm = $6,
                organization_id = $7,
                provider = $8,
                additional_informations = $9
            WHERE id = $1"#,
            bin.id.value(),
            bin.number.as_str(),
            bin.coordinate.latitude(),
            bin.coordinate.longitude(),
            bin.volume.liters(),
            bin.depth.centimeters() as i32,
            bin.organization_id().value(),
            bin.provenance().provider().map(|p| p.as_str().to_owned()),
            bin.provenance().additional_info().cloned(),
        )
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn delete(&self, id: Id<Bin>) -> Result<(), RepositoryError> {
        let result = sqlx::query!("DELETE FROM bins WHERE id = $1", id.value())
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }
        Ok(())
    }
}
