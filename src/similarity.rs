pub fn calculate_similarity(
    concept1: &str,
    concept2: &str,
) -> f64 {

    if concept1.to_lowercase()
        == concept2.to_lowercase()
    {
        return 1.0;
    }

    let synonyms = vec![
        ("heart attack", "myocardial infarction"),
        ("renal failure", "chronic kidney disease"),
        ("diabetes mellitus", "type 2 diabetes"),
    ];

    for (a, b) in synonyms {

        if (concept1.eq_ignore_ascii_case(a)
            && concept2.eq_ignore_ascii_case(b))
            ||
           (concept1.eq_ignore_ascii_case(b)
            && concept2.eq_ignore_ascii_case(a))
        {
            return 0.97;
        }
    }

    0.45
}

pub fn classify(score: f64) -> String {

    if score >= 0.90 {
        "Equivalent".to_string()
    } else if score >= 0.70 {
        "Related".to_string()
    } else {
        "Different".to_string()
    }
}