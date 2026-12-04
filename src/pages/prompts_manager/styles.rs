//! Styles for PromptsManager deep module

pub const PROMPT_MANAGER_CSS: &str = r#"
.prompts-manager-container {
    background: #020617;
    color: #f8fafc;
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    font-family: 'Outfit', sans-serif;
    overflow: hidden;
    margin: -24px;
    height: 100vh;
}
.logo-header {
    padding: 18px 30px;
    border-bottom: 1px solid #334155;
    background: #0f172a;
    display: flex;
    align-items: center;
    justify-content: space-between;
}
.logo-title {
    font-size: 1.3rem;
    font-weight: 800;
    background: linear-gradient(to right, #38bdf8, #818cf8);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
}
.back-link {
    color: #94a3b8;
    text-decoration: none;
    font-size: 0.85rem;
    display: flex;
    align-items: center;
    gap: 6px;
    transition: 0.2s;
}
.back-link:hover { color: #38bdf8; }
.layout-workspace {
    flex: 1;
    display: flex;
    overflow: hidden;
}
.left-pane {
    width: 320px;
    background: #0f172a;
    border-right: 1px solid #334155;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    padding: 20px;
    gap: 15px;
    flex-shrink: 0;
}
.right-pane {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: radial-gradient(circle at 80% 20%, rgba(56, 189, 248, 0.05), transparent 40%);
}
.prompt-card {
    background: rgba(15, 23, 42, 0.85);
    border: 1px solid #334155;
    border-radius: 12px;
    padding: 20px;
    cursor: pointer;
    transition: 0.3s;
}
.prompt-card:hover {
    transform: translateY(-2px);
    border-color: #38bdf8;
    box-shadow: 0 4px 20px -5px rgba(56, 189, 248, 0.2);
}
.prompt-card.active {
    border-color: #818cf8;
    background: rgba(129, 140, 248, 0.1);
}
.prompt-card h3 {
    margin: 0 0 10px 0;
    font-size: 1.1rem;
    display: flex;
    justify-content: space-between;
    align-items: center;
}
.prompt-version-tag {
    font-size: 0.75rem;
    background: rgba(56, 189, 248, 0.2);
    color: #38bdf8;
    padding: 2px 8px;
    border-radius: 20px;
    border: 1px solid rgba(56, 189, 248, 0.3);
    font-weight: 600;
}
.prompt-card p {
    margin: 0;
    font-size: 0.85rem;
    color: #94a3b8;
    line-height: 1.4;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
}
.prompt-card-footer {
    margin-top: 15px;
    display: flex;
    justify-content: space-between;
    font-size: 0.75rem;
    color: #64748b;
}
.editor-header {
    padding: 20px 30px;
    border-bottom: 1px solid #334155;
    background: rgba(15, 23, 42, 0.4);
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
}
.prompt-meta-details h2 { margin: 0 0 5px 0; font-size: 1.5rem; }
.prompt-meta-details p { margin: 0; color: #94a3b8; font-size: 0.85rem; }
.variables-container { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
.variable-badge {
    font-size: 0.75rem;
    background: rgba(148, 163, 184, 0.1);
    color: #94a3b8;
    padding: 2px 8px;
    border-radius: 4px;
    font-family: monospace;
}
.editor-body { flex: 1; display: flex; overflow: hidden; }
.textarea-wrapper {
    flex: 1;
    display: flex;
    flex-direction: column;
    border-right: 1px solid #334155;
}
.textarea-header {
    padding: 10px 20px;
    background: rgba(15, 23, 42, 0.2);
    border-bottom: 1px solid #334155;
    font-size: 0.8rem;
    color: #64748b;
    display: flex;
    justify-content: space-between;
}
.code-textarea {
    flex: 1;
    background: #090d16;
    color: #e2e8f0;
    border: none;
    padding: 20px;
    font-family: 'Fira Code', monospace;
    font-size: 0.9rem;
    line-height: 1.6;
    resize: none;
    outline: none;
}
.history-sidebar {
    width: 280px;
    display: flex;
    flex-direction: column;
    background: rgba(15, 23, 42, 0.2);
    overflow-y: auto;
    flex-shrink: 0;
}
.history-header {
    padding: 15px 20px;
    border-bottom: 1px solid #334155;
    font-weight: 600;
    font-size: 0.9rem;
    display: flex;
    justify-content: space-between;
    align-items: center;
}
.history-timeline { padding: 20px; display: flex; flex-direction: column; gap: 15px; }
.timeline-item {
    border-left: 2px solid #334155;
    padding-left: 15px;
    position: relative;
    padding-bottom: 5px;
}
.timeline-item::after {
    content: '';
    position: absolute;
    left: -6px;
    top: 4px;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: #475569;
    border: 2px solid #020617;
    transition: 0.3s;
}
.timeline-item.active::after {
    background: #38bdf8;
    box-shadow: 0 0 10px #38bdf8;
}
.timeline-version { font-size: 0.85rem; font-weight: 600; color: #f8fafc; display: flex; justify-content: space-between; align-items: center; }
.timeline-date { font-size: 0.7rem; color: #64748b; }
.timeline-desc { font-size: 0.75rem; color: #94a3b8; margin: 4px 0 8px 0; line-height: 1.3; }
.timeline-actions { display: flex; gap: 10px; }
.action-link { font-size: 0.75rem; color: #38bdf8; cursor: pointer; text-decoration: none; transition: 0.3s; }
.action-link:hover { color: #818cf8; }

.editor-footer {
    padding: 20px 30px;
    border-top: 1px solid #334155;
    background: rgba(15, 23, 42, 0.4);
}
.save-form { display: flex; gap: 15px; align-items: center; }
.input-group { display: flex; flex-direction: column; gap: 4px; }
.input-field {
    background: #090d16;
    border: 1px solid #334155;
    border-radius: 6px;
    padding: 8px 12px;
    color: #f8fafc;
    font-family: inherit;
    outline: none;
    font-size: 0.85rem;
}
.input-field:focus { border-color: #38bdf8; }

.ep-btn {
    background: linear-gradient(135deg, #38bdf8, #818cf8);
    color: #020617;
    border: none;
    border-radius: 8px;
    padding: 10px 24px;
    font-weight: 600;
    cursor: pointer;
    font-family: inherit;
    transition: 0.3s;
    font-size: 0.9rem;
    box-shadow: 0 4px 15px rgba(56, 189, 248, 0.3);
}
.ep-btn:hover {
    opacity: 0.95;
    transform: translateY(-1px);
    box-shadow: 0 6px 20px rgba(56, 189, 248, 0.4);
}
.ep-btn-secondary {
    background: #1e293b;
    color: #f8fafc;
    border: 1px solid #334155;
    box-shadow: none;
}
.ep-btn-secondary:hover { background: #334155; box-shadow: none; }

/* Diff Modal */
.modal-overlay {
    position: fixed;
    top: 0; left: 0;
    width: 100vw; height: 100vh;
    background: rgba(2, 6, 23, 0.8);
    backdrop-filter: blur(8px);
    z-index: 100;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    pointer-events: none;
    transition: 0.3s;
}
.modal-overlay.open { opacity: 1; pointer-events: auto; }
.diff-modal {
    width: 90%; height: 80%;
    background: #0f172a;
    border: 1px solid #334155;
    border-radius: 16px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.5);
}
.diff-header {
    padding: 20px 30px;
    border-bottom: 1px solid #334155;
    display: flex;
    justify-content: space-between;
    align-items: center;
}
.diff-body { flex: 1; display: flex; overflow: hidden; background: #090d16; }
.diff-pane { flex: 1; display: flex; flex-direction: column; overflow: hidden; border-right: 1px solid #334155; }
.diff-pane:last-child { border-right: none; }
.diff-pane-title { padding: 10px 20px; background: rgba(15, 23, 42, 0.5); border-bottom: 1px solid #334155; font-size: 0.8rem; color: #38bdf8; font-weight: 600; }
.diff-content { flex: 1; padding: 20px; font-family: monospace; font-size: 0.85rem; line-height: 1.6; overflow-y: auto; white-space: pre-wrap; color: #cbd5e1; }
"#;
