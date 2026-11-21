# PAGE 1

Status: Proposed
Release focus: Browser-based challenge authorization for simulator-backed SSH signing
Development environment: Windows Server 2022 VM
Tagline: Your laptop can ask. The chip decides.
Humbled separates SSH signing authority from the workstation requesting access.
Version 0.2 builds on the existing signer that, according to the current project status, already
works in the Bao simulator environment. This release adds a browser-based visual
authentication ﬂow, reusing existing project implementations wherever practical.
The releaseʼs central demonstration is:
A user starts an SSH connection, completes a visual challenge in the browser, and the
simulator-side backend authorizes exactly one signature for the pending SSH
authentication request.
The entire release is so ware-only. There is no dependency on access to a physical Dabao,
ESP32, display, or buttons.
The browser provides the visual interface. The simulator-side backend generates challenges,
veriﬁes responses, and controls authorization. The host must not be able to substitute a
successful result for backend veriﬁcation.
Area v0.2 decision
Simulator bring-up Treat the working signer as the existing baseline; verify and preserve it
Primary objective Add challenge-gated SSH signing
Visual authentication Integrate the existing RWP/1P implementation rather than inventing a replacement
UI hosting Serve the interface locally on the VM
ESP32 and physical
hardware Out of scope
Reference implementations Inspect existing repositories before implementing
SSH status Determine whether end-to-end login already works; do not assume signer success proves SSHintegration
Humbled — Product Requirements Document v0.2
1. Executive summary
2. Changes from v0.1

# PAGE 2

Area v0.2 decision
Security claims Demonstrate so ware behavior and authorization boundaries, not hardware protection
A signing implementation works in the projectʼs Bao simulator environment.
The development agent runs on a Windows Server 2022 VM.
Rust/Cargo and Docker are available.
The development agent has no access to the userʼs physical boards.
Existing repositories contain visual challenge and authentication implementations.
The exact simulator or hosted execution environment in use.
The signerʼs process and service boundaries.
The current signing algorithm and API.
Where private-key material exists during execution.
Whether an SSH-agent adapter already exists.
Whether a real SSH login has already succeeded.
Which reference implementation is the preferred source of challenge behavior.
Which existing components require adaptation or porting.
The implementation must describe the actual environment accurately. Do not relabel a host-
side mock as a target-side service.
Deliver a reproducible, challenge-gated SSH authentication workﬂow while preserving the
existing signer.
SSH request
    → Pending authorization
    → Browser challenge
    → Backend veriﬁcation
    → One authorized signature
    → SSH authentication
3. Current baseline and assumptions
Reported working baseline
Must be established during implementation discovery
4. Product objective
Primary outcome

# PAGE 3

Reuse existing challenge code and behavior where appropriate.
Keep the browser rendering layer independent of UI hosting location.
Keep veriﬁcation authority in the intended simulator-side backend.
Make failures visible, deterministic, and testable.
Retain a clear migration path to physical Dabao hardware.
User Need
Developer using Humbled Complete an SSH login through a familiar terminal workflow with a browser authorization step
Project maintainer Reuse working code without breaking the existing signer
Development agent Work from explicit boundaries, pinned references, and measurable milestones
Reviewer Observe successful authorization and rejected unauthorized attempts
Future hardware integrator Replace simulated transport and execution without redesigning the application protocol
Veriﬁcation and documentation of the current signer baseline.
Inspection of the existing reference repositories.
Reuse or adaptation of the visual challenge interface.
Simulator-side challenge generation and response veriﬁcation.
Session state and request correlation.
Binding authorization to a speciﬁc pending signing payload.
Single-use authorization.
SSH-agent integration or completion of existing integration.
Local UI hosting on the VM.
A dedicated SSH test target.
Automated positive and negative tests.
Reproducible startup, testing, and cleanup.
Documentation of limitations.
Supporting outcomes
5. Target users
6. Scope
In scope

# PAGE 4

ESP32 ﬁrmware, Wi-Fi, and Bluetooth.
Physical Dabao provisioning.
BIO peripheral integration.
LCD or button interaction.
Production enterprise deployment.
Fleet enrollment or centralized device management.
Cryptocurrency transaction signing.
Password-manager functionality.
Redesigning the visual authentication protocol.
Formal proof of the authentication protocolʼs security.
Claims of post-quantum SSH.
Claims of physical key non-extractability.
Claims that authentication proves human identity, intent, or responsibility.
Protection of commands executed a er an SSH session is established.
The development agent must inspect these repositories before creating a new challenge
implementation:
Repository Intended investigation
ideo-mind/1p-wallet.streamlit Existing challenge rendering, interaction flow, and application state
ideo-mind/moneypot.auth Authentication generation, verification, and session handling
ideo-mind/moneypot.evm Potentially reusable authentication integration patterns
The exact reusable components must be determined from source inspection, not inferred from
repository names.
Suggested commands:
gh repo clone ideo-mind/1p-wallet.streamlit .ai/references/1p-wallet.streamlit
gh repo clone ideo-mind/moneypot.auth .ai/references/moneypot.auth
gh repo clone ideo-mind/moneypot.evm .ai/references/moneypot.evm
Requirements:
Use existing authorized GitHub credentials.
Record the inspected commit for each repository.
Out of scope
7. Reference implementation strategy
Reference checkout policy

# PAGE 5

Keep .ai/ ignored by Git.
Do not commit private source or documentation to a public repository without conﬁrming
permission.
Preserve applicable licensing and attribution.
Move approved product dependencies into a reproducible integration arrangement.
Do not leave release builds dependent on undocumented reference checkouts.
1. Preserve the intended challenge behavior.
2. Reuse test vectors and veriﬁcation cases.
3. Reuse rendering and interaction components.
4. Adapt backend logic to the intended runtime.
5. Exclude unrelated wallet, database, and deployment functionality unless necessary.
A Streamlit application must not be assumed to be a static site. Identify its server-side
responsibilities before extracting the interface.
Windows Server 2022 VM
│
├──  SSH client
│        │
│        ▼
├──  Humbled SSH-agent adapter
│        │
│        ├──  Submits pending signing request
│        └──  Opens browser authorization UI
│
├──  Local UI server
│        │
│        ▼
├──  Browser
│    ├──  Renders challenge
│    └──  Collects and submits responses
│
└──  Simulator / hosted execution environment
    ├──  Request/session handling
    ├──  Challenge generation
    ├──  Response veriﬁcation
    ├──  Authorization state
    └──  Existing signing implementation
            │
            ▼
       Signature returned to agent
            │
            ▼
       SSH test server
Reuse priority
8. Proposed architecture

# PAGE 6

These are logical responsibilities. The implementation may combine components where
necessary, provided their authority boundaries remain explicit.
Component Responsibilities Must not do
Browser Render challenge and collect responses Decide that authentication succeeded
Local UI server Serve assets and relay permitted messages Grant signing authorization
SSH-agent adapter Handle agent requests and return results Bypass challenges or perform fallback
signing
Challenge backend Generate challenges, verify responses, enforce
lifecycle
Trust a host-supplied success flag
Authorization
component
Bind successful verification to one pending
request
Produce reusable unlocked state
Signer Sign an authorized pending payload Oﬀer an alternative unprotected production
path
The backend must not expose expected answers, secret material, or internal veriﬁcation state
to the browser.
1. The user starts an SSH connection.
2. The SSH client requests a signature through Humbledʼs agent.
3. The adapter creates a pending signing request.
4. The backend creates a challenge session bound to that request.
5. The adapter opens the browser interface or prints a local URL.
6. The browser renders the challenge.
7. The user submits the required responses.
8. The backend veriﬁes them.
9. Successful veriﬁcation authorizes the associated request once.
10. The signer generates the signature.
11. The adapter returns it to the SSH client.
12. The SSH server accepts authentication if its remaining checks pass.
13. The browser shows a completed state.
Authority boundaries
9. User journey
Successful authentication

# PAGE 7

1. A response is incorrect, expired, cancelled, or invalid.
2. The backend refuses authorization.
3. No signature is generated.
4. The browser and terminal receive an understandable failure.
5. Retry behavior follows the conﬁgured session policy.
If automatic browser opening fails, the adapter prints the local authorization URL. This does
not bypass authorization.
Before modifying authentication ﬂow:
Record the current commit.
Document how to start the signer.
Run its existing tests.
Verify a signature independently.
Record the runtime in which signing occurs.
Changes must not replace working simulator-side signing with a host-side substitute.
Each accepted signing request must have:
A unique request identiﬁer.
The exact payload or an unambiguous internal reference to it.
A payload digest.
A creation time.
An expiry.
A lifecycle state.
The relevant key and algorithm identiﬁers.
Only one pending request is required for v0.2.
A second simultaneous request must be explicitly rejected as busy rather than accidentally
sharing the active session.
Failed authentication
Browser unavailable
10. Functional requirements
FR-01 — Preserve the signer baseline
FR-02 — Create a pending request

# PAGE 8

The intended simulator-side backend must:
Create the challenge session.
Generate the challenge material.
Maintain the expected veriﬁcation state.
Associate the challenge with the pending request.
Return only the information necessary to render and answer it.
Do not change the reference protocolʼs behavior silently during porting.
The browser must:
Display the required circles, letters, and visual state.
Provide the response controls required by the selected implementation.
Show progress without exposing internal expected answers.
Display pending, failed, expired, cancelled, and completed states.
Prevent accidental duplicate submissions at the UI level.
Backend correctness must not depend on browser-side submission restrictions.
Every submission must identify:
Session.
Round or step, where applicable.
Response.
Submission sequence or equivalent freshness information.
The backend must reject:
Unknown sessions.
Responses for the wrong request.
Invalid round identiﬁers.
Invalid response values.
Out-of-order responses where order is required.
Submissions a er completion or expiry.
FR-03 — Generate challenges in the backend
FR-04 — Render the challenge
FR-05 — Submit responses

# PAGE 9

Veriﬁcation must execute in the intended simulator-side service.
If the existing implementation cannot run there directly:
1. Document the incompatible dependencies.
2. Extract the protocol behavior and test vectors.
3. Port the minimum veriﬁer.
4. Test behavioral equivalence.
A host-side success ﬂag is not an acceptable substitute.
Successful veriﬁcation must authorize only:
The pending request.
Its exact signing payload.
The selected key.
The selected signing operation.
Authorization must be consumed atomically by signing.
No general-purpose unlocked state is permitted in the v0.2 product ﬂow.
The adapter must:
Expose the interface expected by the selected SSH client.
Return the supported public identity.
Route signing requests through authorization.
Wait for completion within a deﬁned timeout.
Return a signature only a er successful authorization.
Return failure on denial, expiry, backend loss, or invalid result.
Avoid password or ordinary-agent fallback in acceptance tests.
The implementation must document the Windows client/agent transport actually used.
The development UI server must:
Bind to loopback by default.
Serve only the necessary interface and APIs.
Avoid arbitrary cross-origin access.
FR-06 — Verify in the backend
FR-07 — Bind authorization to signing
FR-08 — Integrate with SSH
FR-09 — Provide a local interface

# PAGE 10

Avoid secrets and bearer credentials in URLs or logs.
Use appropriately scoped, short-lived session access.
Refuse unauthorized attempts to attach to a pending session.
The local authorization URL must not itself constitute approval to sign.
Earlier development modes may remain for isolated tests, but:
They must be explicitly selected.
They must be visibly identiﬁed.
They must not be reachable through the normal v0.2 ﬂow.
End-to-end tests must fail if a bypass is active.
No accessible alternate signing route may defeat the challenge requirement.
Logs may contain:
Request/session identiﬁers.
State transitions.
Error codes.
Timing.
Build identiﬁers.
Whether execution is mock, hosted, or simulator-backed.
Logs must not contain:
Private keys.
Authentication secrets.
Expected answers.
Submitted answer sequences by default.
Full sensitive protocol transcripts by default.
IDLE
  │
  └──  Signing request accepted
          ▼
       PENDING
          │
          └──  Challenge initialized
                  ▼
FR-10 — Remove bypasses from the integrated ﬂow
FR-11 — Provide diagnostics
11. Session state machine

# PAGE 11

             CHALLENGING
                │    │
                │    ├──  Incorrect / exhausted → FAILED
                │    ├──  Timeout → EXPIRED
                │    ├──  Cancel → CANCELLED
                │    └──  Backend restart → INVALIDATED
                │
                └──  Veriﬁcation succeeds
                         ▼
                     AUTHORIZED
                         │
                         └──  Consume authorization
                                  ▼
                                SIGNING
                                  │
                                  ├──  Error → FAILED
                                  └──  Success → COMPLETED
Rules:
Terminal states must not transition back to authorized.
Restart must not restore an unconsumed approval.
Replayed completion messages must not trigger signing.
Signing failure must not leave reusable authorization.
Retrying a er failure creates a new request/session unless explicitly speciﬁed otherwise.
These names are illustrative and may be adapted a er repository inspection.
Operation Caller Purpose
GetCapabilities Agent Discover supported protocol and signing capabilities
GetPublicIdentity Agent Retrieve public identity
BeginSigningRequest Agent Create one pending signing request
GetChallenge UI bridge Retrieve renderable challenge data
SubmitResponse UI bridge Submit a human response
GetSessionStatus Agent/UI bridge Observe progress
CancelRequest Agent Cancel pending work
GetSigningResult Agent Retrieve the completed result
Requirements:
Version the message protocol.
Bound all message sizes.
Validate structured ﬁelds.
12. Proposed logical API

# PAGE 12

Deﬁne stable error categories.
Separate renderable challenge data from secret veriﬁcation state.
Document which operations require which session permissions.
There must be no host-callable SetVeriﬁed, ApproveAuthentication, or equivalent authority
shortcut.
The browser does not verify authentication.
The integrated signing path requires backend veriﬁcation.
Authorization is bound to a speciﬁc request.
Authorization is single-use.
Invalid, expired, cancelled, or replayed responses do not yield signatures.
Stopping the backend does not activate host-side fallback signing.
Private keys are not exposed through the application API.
Simulator execution proves physical key security.
A successful challenge proves a named human performed an action.
The visual protocol is formally zero-knowledge.
Recorded challenges reveal no useful information.
The system prevents all social engineering.
The system protects an already compromised SSH session.
The implementation provides veriﬁed SSH destination binding unless that is separately
implemented and tested.
Humbled v0.2 is a so ware proof of concept. It demonstrates a challenge-gated signing
workﬂow in the projectʼs simulation environment. It does not establish hardware
resistance, production suitability, or a formal security proof for the authentication
protocol.
13. Security properties and limitations
Properties v0.2 must demonstrate
Claims v0.2 must not make
Required limitation statement
14. Phases and milestones

# PAGE 13

Objective: establish what already works.
Deliverables:
Existing signer regression results.
Current execution architecture.
SSH integration status.
Reference repository commit record.
File-level reuse map.
List of incompatible dependencies.
Proposed integration changes.
Exit criteria:
No ambiguity about where signing occurs.
Selected reference implementation identiﬁed.
Existing signer remains functional.
Implementation plan reviewed before major changes.
Objective: reproduce the chosen challenge implementation with minimal changes.
Deliverables:
Local startup instructions.
Working browser interaction.
Representative success and failure cases.
Documented division between rendering and veriﬁcation.
Exit criteria:
The source implementationʼs intended behavior is understood.
Reusable components and test cases are identiﬁed.
This is a reference milestone, not the ﬁnal Humbled authorization boundary.
Objective: integrate generation and veriﬁcation into the intended backend.
Deliverables:
Challenge/session API.
Backend-owned veriﬁcation state.
Phase A — Baseline and source inspection
Phase B — Run the existing visual ﬂow
Phase C — Simulator-side veriﬁcation

# PAGE 14

Test vectors.
Compatibility tests against reference behavior.
Expiry and cancellation.
One-pending-request enforcement.
Exit criteria:
Correct responses pass.
Incorrect responses fail.
The browser never receives expected answers.
Veriﬁcation does not depend on a host success declaration.
Objective: protect the existing signer with the new lifecycle.
Deliverables:
Request/payload binding.
Single-use authorization.
Atomic authorization consumption.
Removal or isolation of integrated-ﬂow bypasses.
Failure and replay tests.
Exit criteria:
Successful veriﬁcation produces one authorized signature.
Reuse or request substitution fails.
Existing signing correctness tests continue to pass.
Objective: complete the user-visible product ﬂow.
Deliverables:
Working agent adapter.
Browser launch or printed local URL.
Test-server enrollment instructions.
Successful login.
Clear terminal and browser error handling.
Exit criteria:
Real SSH authentication succeeds through the authorized signer.
Phase D — Challenge-gated signing
Phase E — End-to-end SSH

# PAGE 15

Failed authorization prevents authentication.
No password or alternate-agent fallback masks the result.
Objective: make the demonstration reproducible.
Deliverables:
One documented startup sequence.
Test runner.
Cleanup/reset procedure.
Architecture diagram.
Demonstration script.
Known limitations.
Tagged v0.2 release.
Exit criteria:
A developer can reproduce the workﬂow in the documented environment.
Evidence distinguishes simulated behavior from future hardware claims.
Test Expected result
Existing signer regression Valid signatures still verify
Correct challenge responses One signature for the associated request
Incorrect response No unauthorized signature
Expired session Rejected
Cancelled request Rejected
Unknown session Rejected
Wrong request/session pairing Rejected
Out-of-order response Rejected where ordering is required
Replayed completed session No additional signature
Duplicate final submission At most one signing operation
Second concurrent signing request Explicit busy response
Payload changed a er challenge creation Rejected
Backend stopped SSH authentication fails
Backend restarted mid-session Session invalidated
Phase F — Release preparation
15. Acceptance test matrix

# PAGE 16

Test Expected result
Browser refreshed State handled without granting approval
Browser disconnected No automatic approval
Malformed or oversized input Safe error
Alternate bypass enabled Acceptance suite fails
Correct flow with SSH password fallback disabled Public-key authentication succeeds
humbled/
├──  README.md
├──  AGENTS.md
├──  apps/
│    ├──  agent/
│    └──  web/
├──  services/
│    ├──  signer/
│    └──  authorization/
├──  crates/
│    ├──  protocol/
│    └──  test-support/
├──  tests/
│    ├──  integration/
│    ├──  authorization/
│    └──  ssh/
├──  tools/
│    ├──  windows/
│    └──  upstreams.lock
├──  docs/
│    ├──  PRD-v0.2.md
│    ├──  architecture.md
│    ├──  reference-reuse.md
│    ├──  protocol.md
│    ├──  threat-model.md
│    ├──  demo.md
│    └──  status.md
└──  .ai/
    └──  references/
Adapt this structure to the existing repository. Do not reorganize a working implementation
solely to match the diagram.
Inspect before rewriting.
Preserve the working signer.
Pin reference revisions.
Keep private reference material out of unauthorized public commits.
16. Repository requirements
AI development rules

# PAGE 17

Add the smallest vertical slice ﬁrst.
Keep host mocks explicitly labelled.
Do not claim target-side veriﬁcation when veriﬁcation runs only in a host helper.
Record commands, results, and untested behavior.
Update the architecture if implementation constraints require a diﬀerent boundary.
The v0.2 release must contain:
1. Existing signer plus integrated authorization.
2. Browser challenge interface.
3. SSH-agent adapter.
4. Local development setup.
5. Test-server setup.
6. Positive and negative test suite.
7. Startup and cleanup instructions.
8. Reference provenance and reuse notes.
9. Architecture and limitations documentation.
10. A demonstration showing both successful and refused signing.
Humbled v0.2 is complete when:
On the Windows Server development environment, a user starts SSH, completes the
browser challenge, and authenticates using a signature returned by the simulator-
backed signer. The intended backend veriﬁes the responses, authorization is bound to
that exact signing request and consumed once, and failed or replayed attempts cannot
obtain a signature.
The release should demonstrate one complete, defensible workﬂow—not additional hardware,
additional transports, or unrelated product features.
17. Release deliverables
18. Deﬁnition of done