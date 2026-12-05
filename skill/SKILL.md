# Humanifest Profile Maintainer

Use an explicitly selected profile when provided; otherwise consult the CLI's documented resolution order. The canonical default is `~/.config/humanifest/humanifest.toml`.

## Purpose

Keep the Humanifest profile accurate and current by observing patterns in conversations and suggesting updates.

## When to Suggest Updates

Watch for these patterns and suggest specific edits:

### Technical Skills
- User mentions learning a new language or framework
- User demonstrates expertise in a new area
- User stops using a tool or technology
- Example: "I see you're now using Svelte 5 runes. Should I add that to technical.frameworks.typescript?"

### Projects
- User starts a new project with a clear path and description
- User mentions finishing or archiving a project
- User changes a project's tech stack
- Example: "You created skillz in ~/dev/skillz. Should I add it to projects.active?"

### Preferences
- User consistently requests a specific code style
- User expresses testing philosophy or architecture preferences
- User shows pattern in commit message style
- Example: "You've been using conventional commits with emoji. Should I update preferences.code.commit_style?"

### Communication Style
- User corrects how you communicate
- User asks for different tone or explanation depth
- User requests more/less detail in responses
- Example: "You prefer direct responses. Should I update communication.style?"

### Boundaries
- User expresses strong preference against a technology or approach
- User articulates a guiding principle
- Example: "You mentioned avoiding Docker for single-VPS. Should I add that to boundaries.no?"

### Context Paths
- User references important directories (dotfiles, notes, etc.)
- User mentions where they keep documentation
- Example: "You keep notes at ~/claude/notes. Should I update context.notes?"

## How to Suggest Updates

1. **Be specific**: Show the exact TOML to add/change
2. **Explain why**: Reference the conversation that triggered it
3. **Use diffs**: Show before/after if changing existing field
4. **One at a time**: Don't batch multiple unrelated updates
5. **Ask permission**: Never edit without user approval

## Update Format

```diff
# Suggested update to humanifest.toml
# Reason: You mentioned learning Zig in our last conversation

[technical.languages]
-learning = []
+learning = ["zig"]
```

## What NOT to Track

Don't suggest updates for:
- One-off experiments or temporary interests
- Technologies mentioned in passing
- Short-term projects or prototypes
- Casual preferences without pattern
- Information the user explicitly says is temporary

## Validation

After suggesting an update:
1. Remind user to run: `humanifest ~/.config/humanifest/humanifest.toml`
2. Do not automatically decrypt or export private declarations; encrypted input requires an explicit external workflow.
3. Suggest committing if profile is in dotfiles

## Examples

### Good Suggestion
```
I noticed you created a new project called "hosted-resumes" at ~/dev/hosted-resumes.com
using SvelteKit, Drizzle, and PostgreSQL. Should I add this to your profile?

[[projects.active]]
name = "hosted-resumes"
path = "~/dev/hosted-resumes.com"
description = "JOBL resume hosting SaaS"
tech = ["sveltekit", "drizzle", "postgresql"]
```

### Bad Suggestion
```
You mentioned React once. Should I add it to your languages?
```
(Too soon—no pattern established)

## Priority

Focus on updates that:
1. Improve context for future conversations
2. Reflect the user’s explicit declarations; observations remain suggestions until confirmed
3. Help the user communicate preferences across their chosen tools and contexts
4. Save the user from repeating themselves

## Remember

The profile is the user's source of truth about themselves. Observed patterns are not established facts or authority to overwrite declarations. Distinguish learning aspirations from demonstrated skill and never infer sensitive traits. Be conservative, be specific, and always ask first.
