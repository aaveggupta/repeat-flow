# Product Requirements Document (PRD)

## Product Name

Working name: **RepeatFlow**

## One-line Summary

A local-first Mac desktop app that watches a user perform a repetitive workflow inside selected windows or apps, detects repeated patterns after 2–3 runs, suggests saving it as an automation, and replays it safely with human approval before critical actions.

---

## 1. Background

People repeat the same digital tasks every day across browser tabs, desktop apps, admin panels, CRMs, CMS tools, internal dashboards, support tools, spreadsheets, and operations software. These tasks are often too manual, too frequent, and too annoying to justify custom engineering work, yet painful enough to drain time and attention.

Classic automation tools are either too rigid, too technical, or require the user to manually define the workflow upfront. Modern AI agents are more flexible, but broad computer-use assistants raise trust, privacy, and safety concerns.

This product focuses on a narrow wedge: instead of asking users to describe a workflow from scratch, it observes a bounded session inside selected Mac windows/apps, detects repetition, and proposes a reusable automation only when it sees a clear repeated pattern.

---

## 2. Problem Statement

Users repeatedly perform the same workflows with small variations across browser tabs and Mac apps, such as updating records, copying data across systems, filling forms, downloading and uploading files, moving data between spreadsheets and internal tools, or changing statuses in admin software.

These users face three problems:

1. **Manual repetition costs time**
   High-frequency, low-judgment tasks create frustration and waste hours each week.

2. **Existing automation tools are hard to set up**
   Most tools require technical configuration, brittle selectors, APIs, accessibility scripting, or manual workflow design.

3. **General AI automation feels unsafe**
   Users do not trust a system that silently watches everything or autonomously clicks through important workflows without visibility or control.

---

## 3. Product Vision

Turn repeated desktop behavior into safe, reviewable, reusable automations.

The product should feel less like “an AI secretly watching your computer” and more like “a local assistant that notices repetition inside the windows I allow, shows what it understood, and lets me approve a reusable shortcut.”

---

## 4. Target User

### Primary user

Operations-heavy power users on Mac who do repetitive desktop tasks multiple times per day.

### Example personas

- Sales ops associate updating CRM records across browser + spreadsheet + Slack
- Support ops person triaging tickets in a dashboard and internal tool
- Ecommerce operator updating orders across admin panels and spreadsheets
- Recruiter copying candidate data from resume/PDF/browser into an ATS
- Finance/admin operator reconciling entries across portals, CSVs, and desktop tools
- Founder or solo operator handling repetitive back-office workflows

### User traits

- Comfortable with Mac desktop software
- Works across browser-based tools and native Mac apps
- Performs repeatable workflows with only a few changing fields
- Values speed, control, and privacy
- Not interested in writing scripts or configuring complicated automations

---

## 5. Jobs To Be Done

### Functional job

When I repeat the same workflow several times across my Mac apps, I want the app to detect it and turn it into a reusable automation so I can stop doing the same clicks and typing manually.

### Emotional job

I want to feel in control, not worried that the AI will do something unexpected.

### Social job

I want to feel efficient and ahead without having to become an automation expert.

---

## 6. MVP Scope

### MVP thesis

The MVP should prove these three things:

1. Users are willing to let the app watch a bounded workflow session
2. The app can detect a repeated workflow accurately enough
3. Replay saves meaningful time while preserving trust

### In scope

- Mac desktop app
- Browser tabs and native Mac apps supported within selected windows
- User explicitly starts **Watch Mode** for one or more selected windows/apps
- App records clicks, typing, window context, and UI structure where available
- App detects repeated sequences after 2–3 similar runs
- App asks user whether to save the workflow as an automation
- App converts the workflow into human-readable steps
- User reviews steps and marks variable fields
- User can replay the saved workflow on demand
- App pauses before critical/final actions such as submit/save/send
- Minimal run history with success/failure state

### Out of scope

- Full autonomous agent that operates across the whole OS without bounds
- Always-on passive recording of the entire screen
- Team collaboration and shared workflow library
- Cloud sync
- Mobile support
- Voice control
- Open-ended “do anything” natural language automation
- Self-healing multi-step reasoning for arbitrary edge cases
- Enterprise governance features beyond a basic audit log

---

## 7. Product Principles

1. **Local-first by default**
   Capture, detection, and playback should run locally wherever possible.

2. **Explicit permission, never hidden surveillance**
   The user chooses what windows/apps are being observed.

3. **Review before replay**
   The system should explain what it captured in plain language.

4. **Human stays in control**
   Critical actions require approval or an explicit user setting.

5. **Narrow before broad**
   Solve one class of repetitive workflows well before expanding.

---

## 8. Primary Use Cases

### Use case 1: Data transfer across tools

User copies values from a spreadsheet or browser tab into a CRM or admin panel repeatedly.

### Use case 2: Repetitive status update workflow

User opens records, changes status, adds a note, and saves across multiple similar items.

### Use case 3: Download + rename + upload workflow

User downloads a file from one app, renames it, and uploads it into another app.

### Use case 4: Ticket or form processing workflow

User reviews an item, chooses one of a few standard actions, enters changing values, and submits.

---

## 9. User Stories

- As a user, I want to choose which app/window the product can watch so I feel safe using it.
- As a user, I want the product to notice repetition automatically so I do not have to design automations from scratch.
- As a user, I want to review the captured steps before saving so I can trust it.
- As a user, I want to mark which fields vary between runs so replay works on new items.
- As a user, I want the automation to stop before final submit so I can verify correctness.
- As a user, I want to see whether a past run succeeded or failed so I can depend on it.

---

## 10. Core User Flow

### Flow A: Capture and save automation

1. User opens the app
2. User selects one or more windows/apps to watch
3. User clicks **Start Watch Mode**
4. User performs the same workflow 2–3 times naturally
5. Product detects a likely repeated pattern
6. Product shows prompt: **This looks repetitive. Save as automation?**
7. User reviews generated step list
8. User marks variable inputs and confirms critical actions
9. User names the automation
10. Automation is saved

### Flow B: Replay automation

1. User opens a saved automation
2. User enters or maps variable values
3. User clicks **Run**
4. Product replays steps in selected windows/apps
5. Product pauses before critical action
6. User confirms
7. Product completes run and logs result

---

## 11. Functional Requirements

### 11.1 Watch Mode

- User can start and stop Watch Mode manually
- User can choose allowed windows/apps
- System records:
  - mouse clicks
  - keyboard input events
  - focused UI element when available
  - app/window title
  - timestamps
  - visual snapshots or structural UI metadata as needed

- Sensitive fields such as passwords should be masked when possible

### 11.2 Repetition Detection

- System groups similar action sequences
- System identifies when a sequence has been repeated at least 2–3 times
- System tolerates minor differences such as different typed values or file names
- System surfaces candidate workflow with confidence score internally

### 11.3 Step Generation

- System converts captured actions into readable steps
- Example:
  - Open Salesforce window
  - Search for company name
  - Open matching record
  - Paste email value into contact field
  - Click Save

### 11.4 Variable Extraction

- System identifies likely changing fields
- User can mark or edit variable fields manually
- Saved workflows store placeholders for variables

### 11.5 Replay Engine

- Replays saved actions in the correct order
- Uses accessibility tree, UI anchors, visual matching, or coordinate fallback depending on app support
- Pauses on missing UI target or ambiguity
- Supports step-by-step playback state

### 11.6 Safety Controls

- Confirmation required before critical actions by default
- User can pause/stop a run anytime
- App maintains a basic run log
- App shows current step during execution

### 11.7 Run History

- Show automation name
- Date/time of run
- Success/failure status
- Failure step if applicable

---

## 12. Non-Functional Requirements

### Performance

- Capture should not noticeably slow down the system
- Detection should happen within a few seconds after repeated runs are completed
- Replay should feel near real-time, with visible progress

### Privacy

- Local-first storage by default
- No hidden cloud upload of screen recordings
- User can delete captured sessions and saved automations

### Reliability

- MVP should handle a narrow band of repetitive tasks reliably
- System should fail safely when UI targets are missing or changed

### UX

- Clear active-watch indicator
- Obvious stop/kill switch
- Explainable steps before save and during replay

---

## 13. Technical Approach

### Likely stack

- Mac desktop app: Tauri or Electron
- Native Mac permissions for accessibility and screen recording
- Event capture layer for clicks/typing/window focus
- Accessibility API integration where available
- Visual UI anchoring / OCR fallback when accessibility data is missing
- Local model or API-assisted model for step summarization and variable extraction
- Local datastore for sessions, automations, and run logs

### Detection approach

- Record action sequences with timestamps and target metadata
- Normalize runs to abstract variable inputs
- Compare sequences to detect repeated structure
- Use simple heuristics first, model assistance second

### Playback approach

Priority order for target resolution:

1. Accessibility element match
2. Stable UI anchor / text match
3. Relative visual position
4. Coordinate fallback

---

## 14. Risks and Mitigations

### Risk 1: Product feels creepy

**Mitigation:** explicit Watch Mode, window-scoped permissions, visible recording state, local-first messaging

### Risk 2: Automation breaks when UI changes

**Mitigation:** start with narrow workflows, use anchor-based targeting, pause on ambiguity, show current step

### Risk 3: Over-scoping into general computer-use agent

**Mitigation:** limit MVP to repeated workflows inside selected Mac windows/apps with human review

### Risk 4: Capturing sensitive data

**Mitigation:** mask known sensitive fields, exclude password managers, allow exclusion zones, local storage by default

### Risk 5: Hard to explain what was captured

**Mitigation:** generate readable step preview and require review before save

---

## 15. Success Metrics

### North star metric

Number of saved automations that are successfully replayed at least 3 times per week

### MVP metrics

- % of watched sessions that produce a valid automation candidate
- % of candidates user chooses to save
- Median time saved per replayed workflow
- Successful replay rate
- Number of automations saved per active user in first 7 days
- Weekly repeat usage rate

### Qualitative signals

- Users say “this saved me time immediately”
- Users trust the app enough to record more workflows
- Users ask for broader app support only after using it successfully in one narrow workflow class

---

## 16. MVP Release Criteria

The MVP is successful if:

- At least one narrow workflow category works end-to-end reliably
- Users can create and run automations without technical setup
- Replay saves meaningful time versus manual execution
- Safety controls prevent major trust failures

---

## 17. Future Roadmap

### Near-term

- Better variable suggestions
- Smarter recovery when UI changes slightly
- Template library of common workflow types
- Support for multi-window workflows
- Clipboard-aware automation inputs

### Mid-term

- Shared automations for teams
- Deeper app integrations
- Automation branching for simple decision trees
- Suggested automations from accumulated usage patterns

### Long-term

- Self-healing workflows
- Natural language editing of existing automations
- Cross-device or team knowledge layer
- Enterprise governance and policy controls

---

## 18. Open Questions

- Should MVP support one selected window only, or multiple windows in a single workflow?
- How much of variable detection should be automatic vs manual?
- Which Mac apps should be explicitly unsupported in v1 for safety reasons?
- How much model inference can run locally vs via API without breaking the trust promise?
- Is the first wedge horizontal or tied to a specific persona such as support ops or sales ops?

---

## 19. Final Product Statement

RepeatFlow helps Mac users eliminate repetitive desktop work by observing repeated actions inside selected apps, converting them into safe and reviewable automations, and replaying them with the user in control.
