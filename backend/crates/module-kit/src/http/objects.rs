use std::collections::HashSet;

use domain::shared::{error::ValidationError, geo::BoundingBox};
use serde::Deserialize;
use uuid::Uuid;

use crate::error::{Malformed, ServiceError};

/// Body of a task module's state request for a set of inventory objects.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ObjectIdsBody {
    pub ids: Vec<Uuid>,
}

impl ObjectIdsBody {
    pub const MAX: usize = 1000;

    pub fn checked(self) -> Result<Vec<Uuid>, ServiceError> {
        if self.ids.is_empty() {
            return Err(ValidationError::EmptyString { field: "ids" }.into());
        }
        if self.ids.len() > Self::MAX {
            return Err(ValidationError::TooLong {
                field: "ids",
                max: Self::MAX,
                got: self.ids.len(),
            }
            .into());
        }
        let mut seen = HashSet::new();
        Ok(self.ids.into_iter().filter(|id| seen.insert(*id)).collect())
    }
}

/// Map section of a task module's state request: `bbox=swLat,swLng,neLat,neLng`.
#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct BboxQuery {
    pub bbox: String,
}

impl BboxQuery {
    pub fn parse(&self) -> Result<BoundingBox, ServiceError> {
        let malformed = |detail: String| ServiceError::Malformed {
            kind: Malformed::BoundingBox,
            detail,
        };
        let parts: Vec<&str> = self.bbox.split(',').collect();
        let [sw_lat, sw_lng, ne_lat, ne_lng] = parts[..] else {
            return Err(malformed(format!(
                "expected 'swLat,swLng,neLat,neLng', got {} parts",
                parts.len()
            )));
        };
        let number = |raw: &str| {
            raw.trim()
                .parse::<f64>()
                .map_err(|e| malformed(format!("{raw:?}: {e}")))
        };
        Ok(BoundingBox::try_new(
            number(sw_lat)?,
            number(sw_lng)?,
            number(ne_lat)?,
            number(ne_lng)?,
        )?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(n: usize) -> ObjectIdsBody {
        ObjectIdsBody {
            ids: (0..n).map(|_| Uuid::new_v4()).collect(),
        }
    }

    #[test]
    fn ids_accepts_one_to_a_thousand() {
        assert_eq!(body(1).checked().unwrap().len(), 1);
        assert_eq!(body(ObjectIdsBody::MAX).checked().unwrap().len(), 1000);
    }

    #[test]
    fn ids_refuses_empty_and_a_thousand_and_one() {
        assert!(matches!(
            body(0).checked(),
            Err(ServiceError::Validation(_))
        ));
        assert!(matches!(
            body(ObjectIdsBody::MAX + 1).checked(),
            Err(ServiceError::Validation(_))
        ));
    }

    #[test]
    fn ids_drops_duplicates_keeping_order() {
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        let ids = ObjectIdsBody {
            ids: vec![a, b, a, b, a],
        }
        .checked()
        .unwrap();
        assert_eq!(ids, vec![a, b]);
    }

    fn bbox(raw: &str) -> Result<BoundingBox, ServiceError> {
        BboxQuery { bbox: raw.into() }.parse()
    }

    #[test]
    fn bbox_parses_sw_lat_sw_lng_ne_lat_ne_lng() {
        let parsed = bbox("54.7, 9.4,54.8,9.5").unwrap();
        assert_eq!(parsed, BoundingBox::try_new(54.7, 9.4, 54.8, 9.5).unwrap());
    }

    #[test]
    fn bbox_refuses_three_parts_and_out_of_range() {
        assert!(matches!(
            bbox("1,2,3"),
            Err(ServiceError::Malformed {
                kind: Malformed::BoundingBox,
                ..
            })
        ));
        assert!(matches!(
            bbox("a,2,3,4"),
            Err(ServiceError::Malformed { .. })
        ));
        assert!(matches!(
            bbox("95,9,96,10"),
            Err(ServiceError::Validation(_))
        ));
    }
}
