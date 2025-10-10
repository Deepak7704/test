from server.agentic.utils.llm_client import llm
from .nodes import PRState

def aggregator_agent(state: PRState) -> dict:
    """
    Generates a concise, actionable PR review comment.
    Only includes the most relevant issues and suggestions.
    """
    print("aggregator_agent running...")

    # Pick top 2–3 issues from each category
    security = state.get("security_issues", [])[:3]
    quality = state.get("code_quality_issues", [])[:3]
    performance = state.get("performance_issues", [])[:2]
    tests = state.get("test_suggestions", [])[:2]

    pr_title = state.get("pr_title", "PR Review")
    files_changed = state.get("files_changed", [])

    prompt = f"""
You are a senior engineer reviewing PRs. Write a **concise, actionable GitHub review comment** in Markdown. 

Focus **only on the most important issues** and give suggestions in a mentoring tone.

PR Title: **{pr_title}**
Files Changed: {len(files_changed)}

Top Issues Summary:
- Security: {', '.join(security) if security else 'No critical security issues'}
- Code Quality: {', '.join(quality) if quality else 'Looks good'}
- Performance: {', '.join(performance) if performance else 'No major concerns'}
- Tests: {', '.join(tests) if tests else 'Test coverage seems adequate'}

---

Write a review comment that:
- Summarizes key findings in 2–3 sentences
- Provides 3–5 clear, actionable suggestions
- Uses Markdown formatting and emojis
- Does NOT repeat all minor issues
"""

    resp = llm.invoke(prompt)
    review_content = resp.content.strip()

    total_issues = len(security) + len(quality) + len(performance)
    critical_issues = len(security)

    return {
        "final_review": review_content,
        "review_complete": True,
        "total_issues": total_issues,
        "critical_issues": critical_issues,
        "review_status": "changes_requested" if total_issues > 0 else "approved",
    }
