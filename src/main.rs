mod models;
mod similarity;
mod concepts;

use axum::{
    extract::Query,
    routing::{get, post},
    Json,
    Router,
};

use models::{
    SimilarityRequest,
    SimilarityResponse,
    ConceptPair,
    SearchQuery,
};

use concepts::ICD_CONCEPTS;

use similarity::{
    calculate_similarity,
    classify,
};

#[tokio::main]
async fn main() {

    let app = Router::new()
        .route("/", get(root))
        .route("/similarity", post(similarity))
        .route("/concepts", get(get_concepts))
        .route("/search", get(search_concepts));

    let listener =
        tokio::net::TcpListener::bind(
            "127.0.0.1:3000"
        )
        .await
        .unwrap();

    println!(
        "Server running on http://127.0.0.1:3000"
    );

    axum::serve(listener, app)
        .await
        .unwrap();
}

async fn root() -> &'static str {
    "Medical Similarity Checker API"
}

async fn similarity(
    Json(payload): Json<SimilarityRequest>,
) -> Json<SimilarityResponse> {

    let score = calculate_similarity(
        &payload.concept1,
        &payload.concept2,
    );

    let relationship =
        classify(score);

    Json(
        SimilarityResponse {
            similarity: score,
            relationship,
        }
    )
}

async fn get_concepts() -> Json<Vec<ConceptPair>> {

    let concepts: Vec<ConceptPair> = ICD_CONCEPTS
        .iter()
        .map(|(a, b)| ConceptPair {
            term1: a.to_string(),
            term2: b.to_string(),
        })
        .collect();

    Json(concepts)
}

async fn search_concepts(
    Query(params): Query<SearchQuery>,
) -> Json<Vec<String>> {

    let query = params.q.to_lowercase();

    let mut results = Vec::new();

    for (a, b) in ICD_CONCEPTS {

        if a.to_lowercase().contains(&query) {
            results.push(a.to_string());
        }

        if b.to_lowercase().contains(&query) {
            results.push(b.to_string());
        }
    }

    Json(results)
}