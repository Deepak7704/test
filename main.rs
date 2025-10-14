use std::collections::HashMap;

// Define a struct to represent a PR
#[derive(Debug)]
struct SimilarPR {
    ref_id: String,
    context: String,
    score: f32,
}

// Mock function to simulate a vector search
fn search_vector_tool(query: &str, limit: usize) -> Vec<SimilarPR> {
    println!("Searching for query: '{}'", query);

    // Mocked data
    let mut results = Vec::new();
    for i in 1..=limit {
        results.push(SimilarPR {
            ref_id: format!("repo123_pr{}", i),
            context: format!("This is a mock context for PR #{}", i),
            score: 1.0 / i as f32, // just a fake score
        });
    }
    results
}

// Function to fetch context similar to fetch_context_agent
fn fetch_context_agent(pr_number: u32, repo_name: &str) -> HashMap<String, Vec<SimilarPR>> {
    let search_query = format!("PR {} {}", pr_number, repo_name);
    let similar_prs = search_vector_tool(&search_query, 5);

    let mut result = HashMap::new();
    result.insert("similar_prs".to_string(), similar_prs);
    result
}

fn main() {
    let pr_number = 42;
    let repo_name = "my-repo";

    let context = fetch_context_agent(pr_number, repo_name);

    println!("\nFetched similar PRs:");
    if let Some(prs) = context.get("similar_prs") {
        for pr in prs {
            println!(
                "Ref ID: {}, Score: {:.4}, Context: {}",
                pr.ref_id, pr.score, pr.context
            );
        }
    }
}
