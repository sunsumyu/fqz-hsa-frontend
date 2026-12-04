# Healthcare Audit & Punishment Workflow

Manages the full lifecycle of medical insurance audit inspection tasks and administrative punishment enforcement.

## Language

**Punishment Stage**:
A discrete statutory step in the administrative punishment lifecycle with defined entry criteria, document templates, and transition rules.
_Avoid_: Phase, step, page, status_view

**Inspection Task**:
The medical insurance audit entity undergoing investigation and statutory punishment.
_Avoid_: Case, record, audit_item

**Stage Descriptor**:
Declarative metadata specifying a stage's status code, required legal document template, permitted actions, and next transition endpoints.
_Avoid_: StageConfig, PageProps, OptionDict

**Legal Document**:
A standardized statutory record (such as hearing notes, investigation reports, or punishment decisions) produced during a punishment stage.
_Avoid_: Template, note, form_data

**Agent Session**:
A stateful conversational runtime coordinating user inquiries, message queuing, and streaming AI inference telemetry.
_Avoid_: ChatState, AgentContext, StreamManager

**Agent Event**:
A typed domain event emitted from an Agent Session (such as text tokens, reasoning trajectories, SQL execution traces, or compute metrics).
_Avoid_: SseMessage, StreamChunk, RawPacket

**Prompt Version**:
A semantic version Value Object managing template lifecycle revisions and automated patch bumping.
_Avoid_: VersionString, ver, bump_str

**Task Gateway**:
A deep API seam encapsulating HTTP RPC transport, paging parameters, and response framing for inspection and punishment workflows.
_Avoid_: RawPost, ApiClientUrl, RestHelper
