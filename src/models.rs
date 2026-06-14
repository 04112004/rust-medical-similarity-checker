use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct SimilarityRequest {
    pub concept1: String,
    pub concept2: String,
}

#[derive(Debug, Serialize)]
pub struct SimilarityResponse {
    pub similarity: f64,
    pub relationship: String,
}

#[derive(Debug, Serialize)]
pub struct ConceptPair {
    pub term1: String,
    pub term2: String,
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: String,
}