Status: Proposed
Release focus: Multiple clients, a shared application contract, and simulated ESP32 hosting
Development environment: Windows Server 2022 VM
Tagline: Your laptop can ask. The chip decides.
Humbled v0.3 extends the existing authorization and SSH-signing workﬂow with an additional
client and a simulated embedded deployment target.
The release preserves the current application and introduces apps/web2, the existing SvelteKit
application conﬁgured with adapter-static, as a supported client. Both clients must use the
same authoritative backend and preserve the same authorization semantics.
The release then explores serving the static client from a simulated ESP32, with the ESP32
acting only as a static asset server and communication bridge.
The core principle is:
Multiple clients and hosting targets; one authoritative challenge, authorization, and
signing backend.
The release is so ware-only. Physical Dabao and ESP32 hardware are not required.
Humbledʼs signer works in the current Bao simulation environment.
v0.2 is considered complete by the project owner.
The existing application must remain available.
apps/web2 already exists and uses SvelteKit with a static adapter.
The development agent operates on a Windows Server 2022 VM.
Physical development boards are unavailable to the agent.
Humbled — Product Requirements Document v0.3
1. Executive summary
2. Baseline and release assumptions
User-reported baseline
The development agent must record:
The current working commit and startup commands.
Which v0.2 acceptance tests pass.
The actual execution environment of the backend and signer.
The current state of apps/web2.
Whether the repository already has shared API types or a client library.
The selected ESP32 simulatorʼs networking, ﬁrmware, and automation capabilities.
Whether the simulator requires paid features or additional gateway so ware.
“Baseline complete” must not be interpreted as permission to skip regression testing.
Area v0.3 decision
Existing client Preserve it and prevent regressions
Additional client Support the existing apps/web2 application
UI delivery Build a static, responsive client
Shared behavior Define one client/backend contract
Embedded deployment Add simulated ESP32 static hosting
Bridge Relay requests without gaining authorization authority
Hardware Remains out of scope
Backend Preserve working behavior; avoid unnecessary rewrites
Authentication protocol Preserve current behavior rather than redesign it
Release evidence Demonstrate both clients and the simulated deployment path
1. Preserve the working v0.2 ﬂow.
2. Complete apps/web2 as a supported client.
3. Maintain consistent challenge and authorization behavior across clients.
4. Serve the web2 build from a simulated ESP32.
5. Demonstrate the existing signing ﬂow through the simulated bridge.
6. Keep all veriﬁcation and signing decisions in the existing authoritative backend.
Required veriﬁcation before implementation
3. Changes from v0.2
4. Product objectives
Primary objectives
Extract a small shared client library where it reduces duplication.
Make UI deployment independent of backend implementation.
Document a future path from simulated ESP32 to physical ESP32.
Measure static asset size and embedded hosting constraints.
Improve responsiveness, error handling, and development reproducibility.
This release will not:
Remove or replace the existing client.
Rewrite the working signer.
Redesign the authentication protocol.
Run SvelteKitʼs server runtime on the ESP32.
Run Bun or Node on the ESP32 or inside Xous.
Move veriﬁcation into the browser or ESP32.
Require physical boards.
Implement Bluetooth merely to increase scope.
Add enterprise ﬂeet management or cloud services.
Claim that simulator results establish hardware security.
Claim that successful authentication proves human intent or responsibility.
Add unrelated wallet or password-manager functionality.
Humbled v0.3 distinguishes three concepts:
Concept Meaning
Client An application that presents the interaction and communicates with Humbled
Hosting target Where the client’s static assets are served
Authoritative backend The service that generates challenges, verifies responses, controls authorization, and invokes signing
The same web2 build should support multiple hosting targets where practical.
Serving that build from the VM and from an ESP32 must not require maintaining two
independent copies of the interface.
Secondary objectives
5. Non-goals
6. Product model
SSH client
    │
Humbled agent adapter
    │
    ├──────────────  Existing backend / signer
    │                          ▲
    └──  Browser               │
          │                    │
     VM-hosted web2 ──────────┘
SSH client
    │
Humbled agent adapter
    │
Existing backend / signer
    ▲
    │  Application messages
    │
Simulated ESP32
 ├──  Static asset server
 └──  Communication bridge
    ▲
    │  HTTP / selected browser transport
    │
Browser running web2
The diagrams describe logical responsibilities. The actual transport between the simulated
ESP32 and backend must be selected through a feasibility spike.
A simulator-speciﬁc network transport must not be described as veriﬁed UART/SPI
compatibility with future hardware.
Component Responsibilities Must not do
Existing client Continue the supported v0.2 workflow Be removed as a shortcut
apps/web2
Render challenges, collect input, display lifecycle
state Verify responses or grant signing permission
Shared client
package
Encode requests, validate responses, expose
common API behavior Contain secrets or expected answers
VM static server Serve built assets and permitted runtimeconfiguration Become a second authentication backend
7. Target architecture
VM-hosted client
Simulated ESP32 deployment
8. Component responsibilities
Component Responsibilities Must not do
ESP32 firmware Serve assets and relay supported messages Decide authentication success or store the SSHprivate key
Existing backend Own challenges, verification, sessions, andauthorization Trust client-supplied success flags
Existing signer Sign only authorized requests Provide an alternative bypass path
SSH-agent adapter Coordinate SSH requests and return results Fall back silently to host signing
Keep the existing application in the repository.
Preserve its startup instructions.
Run its regression tests before and a er integration.
Do not require migration to web2.
Document which features are supported by each client.
Treat any intentional compatibility change as an explicit decision.
apps/web2 must:
Produce a deployable static build.
Avoid runtime dependencies on SvelteKit server execution.
Render the existing challenge interaction.
Submit responses through the supported backend contract.
Display session progress and outcomes.
Work when served from the documented VM host.
Use the same build artifacts for simulated ESP32 hosting where feasible.
Build-time tooling may use the existing projectʼs supported JavaScript runtime. That tooling is
not required on the embedded host.
The interface must support:
Desktop browser use.
Narrow mobile-sized viewports.
Portrait and landscape layouts where relevant.
Clearly distinguishable response controls.
9. Functional requirements
FR-01 — Preserve the existing application
FR-02 — Complete the static web2 client
FR-03 — Responsive interaction
Readable challenge content.
Visible focus and usable keyboard navigation.
Clear loading, disconnected, and error states.
Responsive layout must not alter challenge meaning.
If the challenge content cannot remain usable below a particular viewport size, document the
supported minimum rather than shrinking it into illegibility.
Both clients must preserve the backendʼs existing semantics for:
Session identiﬁcation.
Round ordering.
Valid response values.
Expiry.
Cancellation.
Completion.
Failed veriﬁcation.
Signing-result handling.
Clients may diﬀer visually. They must not implement incompatible authorization rules.
Document a versioned application contract covering the operations already supported by the
backend.
Where practical, provide shared types and request helpers.
The contract must specify:
Request and response schemas.
Required identiﬁers.
Error codes.
Lifecycle states.
Timeout behavior.
Unsupported-version behavior.
Maximum message sizes.
Adapt to the working backend rather than renaming every operation solely for consistency.
FR-04 — Consistent client behavior
FR-05 — Shared application contract
The client integration must not hard-code one deploymentʼs network address throughout UI
components.
Provide a narrow transport boundary supporting:
Direct communication with the existing backend or development bridge.
Communication through the simulated ESP32.
The two paths must preserve application semantics. They need not use identical low-level
transports.
Public deployment conﬁguration may include:
Backend or bridge endpoint.
Application protocol version.
Connection mode.
Non-secret build information.
It must not include:
Private keys.
Authentication secrets.
Expected responses.
Persistent bearer credentials.
Use either same-origin paths or a documented non-secret conﬁguration mechanism. Do not
require source-code edits for every supported hosting target.
Select and document one embedded-compatible routing strategy:
A single-page interface with minimal routing; or
Client-side routing with an explicitly supported fallback.
Direct navigation and refresh must work for all supported application URLs.
The ESP32 server must not accidentally return the application shell for missing JavaScript, CSS,
or API resources.
FR-06 — Replaceable transport
FR-07 — Runtime conﬁguration
FR-08 — Static routing
The build pipeline must:
Produce an asset manifest.
Report total and per-ﬁle size.
Include required fonts and assets locally.
Avoid unnecessary third-party runtime downloads.
Package assets for the selected simulated ﬂash/ﬁlesystem conﬁguration.
Fail clearly if the selected storage budget is exceeded.
Compression may be used if the server sends correct headers.
Do not select an unrealistic simulated ﬂash capacity merely to avoid reducing an oversized
build.
The simulated ESP32 must:
Start a supported HTTP server.
Serve the web2 entry page.
Serve required JavaScript, CSS, and other assets.
Return appropriate content types.
Handle missing ﬁles predictably.
Expose enough diagnostics to debug startup and serving failures.
The browser renders the application. The simulated ESP32 serves ﬁles; it does not execute the
frontend JavaScript.
The bridge must:
Relay only supported message types.
Preserve request/session correlation.
Apply payload limits.
Report backend unavailability.
Handle timeout and disconnect.
Avoid retrying non-idempotent operations blindly.
Never substitute an authorization decision.
The backend must continue to reject invalid responses, expired sessions, replay, and request
substitution regardless of bridge behavior.
FR-09 — Embedded asset packaging
FR-10 — Simulated ESP32 hosting
FR-11 — ESP32 bridge
Before full integration, prove:
1. The browser can reach the simulated ESP32 server.
2. The simulated ESP32 can reach the required backend endpoint.
3. Return traﬃc works.
4. The arrangement is usable from the Windows VM.
5. Any gateway, subscription, ﬁrewall rule, or forwarding step is documented.
Prefer loopback-only or narrowly scoped exposure.
Do not expose the signing backend publicly merely to work around simulator networking.
web2 must display clear states:
Connecting
Ready
Awaiting challenge
Awaiting response
Submitting
Verifying
Completed
Failed
Expired
Cancelled
Disconnected
Use the backend as the authority for session state.
A refresh, retry, or reconnection must not create approval or cause a second signature.
The integrated deployment must retain:
Exact-request authorization binding.
Single-use authorization.
Existing attempt and expiry rules.
No host-side signing fallback.
No browser- or ESP32-supplied success shortcut.
Rejection of terminal-session replay.
If the current backend does not implement one of these, record it as a release blocker or an
explicit scope decision—not as a property gained from the new UI.
FR-12 — Simulator networking
FR-13 — Connection lifecycle
FR-14 — Preserve signing guarantees
Diagnostics should identify:
Client version.
Hosting mode.
Protocol version.
Bridge/backend connection state.
Request correlation identiﬁers.
Non-secret errors.
Do not log secrets, expected answers, private keys, or response transcripts by default.
1. Start the existing application and backend.
2. Start an SSH request.
3. Complete the existing interaction.
4. Authenticate successfully.
5. Conﬁrm behavior remains unchanged.
1. Start the backend, agent, and local static host.
2. Start an SSH request.
3. Open web2.
4. Complete the challenge.
5. Observe backend veriﬁcation.
6. Receive the signature through the agent.
7. Complete SSH authentication.
1. Start the backend and agent.
2. Start the ESP32 simulation and required gateway.
3. Open the interface served by the simulated ESP32.
4. Start or attach to the permitted authorization session.
5. Complete the challenge through the bridge.
6. Receive one authorized signature.
FR-15 — Diagnostics
10. User journeys
Journey A — Existing client remains usable
Journey B — VM-hosted web2
Journey C — Simulated ESP32-hosted web2
7. Complete SSH authentication.
1. Begin authorization.
2. Stop or disconnect the simulated bridge.
3. Observe a clear connection failure.
4. Conﬁrm no unauthorized signature is generated.
5. Reconnect according to documented session rules.
For v0.3, deﬁne a simple policy:
One pending signing request remains the default.
A second browser must not silently gain control of an active session.
Session attachment requires the existing access mechanism.
Conﬂicting or duplicate submissions must be handled by backend rules.
Completing a session in one client must not enable a second signature from another.
Preserve existing names and structure unless a change is necessary.
Suggested additions:
humbled/
├──  apps/
│    ├──  web/                      # Existing client
│    ├──  web2/                     # SvelteKit static client
│    └──  agent/                    # Existing SSH integration
│
├──  packages/
│    └──  client/                   # Shared contract/helpers if useful
│
├──  ﬁrmware/
│    └──  esp32-web-bridge/
│
├──  sim/
│    └──  esp32/
│        ├──  README.md
│        ├──  conﬁguration/
│        └──  ﬁxtures/
│
├──  tests/
│    ├──  client-contract/
│    ├──  web2/
│    ├──  bridge/
│    └──  end-to-end/
Journey D — Bridge failure
Journey E — Two clients open
11. Repository plan
│
├──  tools/
│    ├──  build-web2/
│    ├──  package-esp32-assets/
│    └──  test-v03/
│
├──  docs/
│    ├──  PRD-v0.3.md
│    ├──  client-contract.md
│    ├──  web2-development.md
│    ├──  esp32-simulation.md
│    ├──  deployment-matrix.md
│    └──  release-v0.3.md
│
└──  .ai/
    └──  references/                # Ignored reference checkouts
Extract shared UI components only when there is demonstrated reuse. A shared contract is
more important than forcing diﬀerent frameworks to share rendering code.
Objective: preserve the working baseline and understand existing code.
Deliverables:
Baseline tag or commit.
Recorded v0.2 test results.
Review of apps/web2.
Existing API and transport map.
Simulator feasibility plan.
Exit criteria:
Existing application still works.
No assumptions remain about where veriﬁcation and signing occur.
Integration changes are identiﬁed before a rewrite begins.
Objective: complete the additional client independently of embedded hosting.
Deliverables:
Static production build.
Responsive challenge interface.
Backend connection.
12. Phases and milestones
Phase A — Freeze and inspect
Phase B — web2 on the VM
Full lifecycle/error states.
Successful SSH ﬂow.
Exit criteria:
web2 completes authorization against the existing backend.
No new veriﬁcation logic exists in the browser.
Existing client regression tests pass.
Objective: prevent behavioral dri .
Deliverables:
Versioned contract documentation.
Shared client helpers where practical.
Contract tests.
Client compatibility matrix.
Exit criteria:
Both clients interpret backend states and errors consistently.
Unsupported versions fail clearly.
Duplicated authentication decision logic is absent.
Objective: establish that the selected simulator can support the deployment.
Deliverables:
Pinned simulator/ﬁrmware setup.
Minimal HTTP server.
Browser-to-simulator connectivity.
Simulator-to-backend connectivity.
Documented gateway requirements and costs.
Exit criteria:
Both required traﬃc paths are demonstrated.
No public exposure of the signer is required.
Blockers are recorded before further investment.
Phase C — Shared contract and consistency
Phase D — ESP32 simulation feasibility
Objective: serve the actual application from the simulated ESP32.
Deliverables:
Build-to-ﬁrmware packaging.
Asset manifest and size budget.
Routing/fallback behavior.
Correct content types and caching behavior.
Loaded application in the browser.
Exit criteria:
Required assets load without third-party runtime dependencies.
Refresh and supported navigation work.
The build ﬁts the selected embedded budget.
Objective: complete authorization through the simulated deployment.
Deliverables:
Supported message forwarding.
Session correlation.
Timeout and disconnect handling.
Full SSH demonstration.
Negative tests.
Exit criteria:
A challenge completed through the ESP32-hosted interface authorizes one pending
signature.
The bridge cannot independently grant approval.
Replay, duplicate submission, and request mismatch remain rejected.
Objective: ship a reproducible multi-client demonstration.
Deliverables:
Tagged release.
Startup and cleanup instructions.
Test report.
Phase E — Static asset hosting
Phase F — Bridge and end-to-end ﬂow
Phase G — Release
Deployment matrix.
Demo recording.
Known limitations.
Exit criteria:
Both clients remain supported.
VM-hosted and simulated ESP32-hosted web2 paths are documented.
No hardware-security claim is inferred from simulation.
Area Test Expected result
Regression Existing client full flow Continues to work
Build web2 static build Produces deployable assets
Runtime Serve build without Bun/Node on target Interface loads
UI Desktop and narrow viewport Readable, usable interaction
Contract Correct response flow Backend accepts as before
Contract Unsupported version Clear rejection
Lifecycle Expired/cancelled session No signing
Routing Refresh supported URL Application loads correctly
Assets Missing JS/CSS Correct failure, not HTML fallback
Packaging Asset budget exceeded Build/package step fails clearly
Simulator Browser reaches ESP32 Static page loads
Simulator ESP32 reaches backend Supported request/response succeeds
Bridge Backend unavailable Clear failure; no approval
Bridge Malformed/oversized payload Rejected safely
Replay Completed session reused No second signature
Concurrency Duplicate final submissions At most one signature
Binding Request A session used for request B Rejected
Multi-client Same session completed from another client No extra signature
Restart ESP32 simulation restarts No authorization created or restored
SSH Correct full flow Public-key authentication succeeds
SSH Bridge/backend stopped Authentication fails without fallback
13. Acceptance test matrix
Preserve working code.
Keep transport details out of UI components.
Use explicit interfaces.
Avoid duplicate authorization logic.
Pin relevant dependencies and simulator conﬁguration.
Document the Windows execution environment.
Provide exact build and startup commands.
Record required external services or subscriptions.
Report build size.
Bound bridge buﬀers and messages.
Avoid loading whole oversized assets into RAM unnecessarily.
Document the selected ﬂash/ﬁlesystem budget.
Explain disconnected, expired, and failed states.
Prevent accidental double submissions in the UI.
Retain backend enforcement even if UI controls are bypassed.
Avoid presenting unveriﬁed host metadata as trusted destination information.
Keep secrets out of static assets and logs.
Limit network exposure.
Restrict origins and session access.
Do not disable protections merely to make simulator networking work.
Risk Mitigation
Static build exceeds embedded storage Measure early; remove unnecessary assets; compress where supported
Simulator networking is unavailable or paid Run feasibility spike first; document requirements
14. Non-functional requirements
Maintainability
Reproducibility
Resource discipline
Usability
Security hygiene
15. Risks and mitigations
Risk Mitigation
UI assumes a server runtime Audit server-only code and replace with backend API calls
Shared client extraction becomes a rewrite Extract incrementally; prioritize contract tests
Existing application regresses Preserve baseline and run both clients in CI/tests
Simulator bridge is mistaken for hardware integration Label deployment mode and document actual transport
Reconnection repeats non-idempotent operations Use request IDs and backend lifecycle enforcement
Two clients race on one session Explicit session access and atomic single-use authorization
If time is constrained:
1. Preserve v0.2.
2. Complete web2 against the existing backend.
3. Establish shared behavioral tests.
4. Prove ESP32 simulator networking.
5. Serve the static build.
6. Add the bridge.
7. Polish the demonstration.
Do not sacriﬁce a working client to achieve an incomplete simulated deployment.
If simulator constraints block the release, document the blocker and ship the multi-client
improvement as an explicitly reduced scope rather than claiming simulated ESP32 integration
is complete.
Humbled v0.3 is complete when:
The existing application remains functional, apps/web2 provides a responsive static
client using the same authoritative backend, and the web2 build can be served through a
simulated ESP32 bridge to complete a real SSH authentication ﬂow. Veriﬁcation and
signing remain in the existing backend, authorization remains request-bound and
single-use, and the deployment is reproducible on the documented development
environment.
16. Release prioritization
17. Deﬁnition of done
18. Development-agent directive
Preserve the current working implementation. Inspect apps/web2 and the existing
backend contract before changing architecture. Complete the static client against the
existing backend ﬁrst, then prove ESP32 simulator networking, then add embedded
asset hosting and message bridging. Do not duplicate veriﬁcation logic, introduce host-
side signing fallback, remove the existing application, or claim physical hardware
validation. Record exact commands, test evidence, limitations, and deployment-speciﬁc
requirements.