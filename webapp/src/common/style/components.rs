pub const BASE_COMPONENTS: &str = r#"
/* Base Component Styles */

/* Buttons */
.btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: var(--space-2) var(--space-4);
  border-radius: var(--radius-md);
  font-weight: 500;
  cursor: pointer;
  transition: background-color var(--transition-fast) var(--easing-standard),
              transform var(--transition-fast) var(--easing-standard),
              box-shadow var(--transition-fast) var(--easing-standard);
  border: none;
  outline: none;
}

.btn:focus {
  box-shadow: 0 0 0 3px rgba(59, 130, 246, 0.3);
}

.btn:active {
  transform: translateY(1px);
}

.btn-primary {
  background-color: var(--primary);
  color: white;
}

.btn-primary:hover {
  background-color: var(--primary-dark);
}

.btn-secondary {
  background-color: var(--neutral-200);
  color: var(--text-primary);
}

.btn-secondary:hover {
  background-color: var(--neutral-300);
}

.btn-danger {
  background-color: var(--error);
  color: white;
}

.btn-danger:hover {
  background-color: #DC2626;
}

.btn-sm {
  padding: var(--space-1) var(--space-3);
  font-size: 0.875rem;
}

.btn-lg {
  padding: var(--space-3) var(--space-5);
  font-size: 1.125rem;
}

/* Cards */
.card {
  background-color: var(--surface);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-sm);
  overflow: hidden;
  transition: transform var(--transition-normal) var(--easing-standard),
              box-shadow var(--transition-normal) var(--easing-standard);
}

.card:hover {
  transform: translateY(-2px);
  box-shadow: var(--shadow-md);
}

/* Form Elements */
.form-group {
  margin-bottom: var(--space-4);
}

.form-label {
  display: block;
  margin-bottom: var(--space-2);
  font-weight: 500;
  color: var(--text-secondary);
}

.form-input,
.form-textarea,
.form-select {
  width: 100%;
  font: inherit;
  padding: var(--space-2) var(--space-3);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background-color: var(--surface);
  color: var(--text-primary);
  transition: border-color var(--transition-fast) var(--easing-standard),
              box-shadow var(--transition-fast) var(--easing-standard);
}

.form-input:focus,
.form-textarea:focus,
.form-select:focus {
  border-color: var(--primary);
  box-shadow: 0 0 0 3px rgba(59, 130, 246, 0.2);
  outline: none;
}

.form-textarea {
  min-height: 100px;
  resize: vertical;
}

/* Media cards */
.media-card {
  display: block;
  background-color: var(--surface);
  border-radius: var(--radius-lg);
  overflow: hidden;
  box-shadow: var(--shadow-sm);
  transition: transform var(--transition-normal) var(--easing-standard),
              box-shadow var(--transition-normal) var(--easing-standard);
}

.media-card:hover {
  transform: translateY(-2px);
  box-shadow: var(--shadow-md);
}

/* the frame carries the aspect ratio, so a card's height never depends on its image having
   loaded (a broken <img> has no natural size and ignores aspect-ratio) */
.media-card-image {
  position: relative;
  overflow: hidden;
  width: 100%;
  aspect-ratio: 4/3;
}

.media-card-image img {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  transition: transform var(--transition-slow) var(--easing-standard);
}

/* shown in place of a thumbnail that failed to load */
.media-card-placeholder {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--space-1);
  background-color: var(--surface-raised);
  color: var(--text-tertiary);
  font-size: 0.8rem;
}

.media-card-placeholder-icon {
  font-size: 1.75rem;
  opacity: 0.6;
}

.media-card:hover .media-card-image img {
  transform: scale(1.05);
}

.media-card-info {
  padding: var(--space-3);
}

.media-card-info .date {
  font-size: 0.875rem;
  color: var(--text-tertiary);
  margin: 0 0 var(--space-1) 0;
}

.media-card-info .note {
  font-size: 1rem;
  color: var(--text-primary);
  margin: 0;
  overflow: hidden;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
}

/* Standard image display in detail view */
.media-detail-page {
  display: flex;
  gap: var(--space-6);
  position: relative;
  height: calc(100vh - 160px);
}

.media-detail-main {
  flex: 0 0 50%;
  max-width: 50%;
  position: sticky;
  top: var(--header-height);
  height: fit-content;
  max-height: calc(100vh - 140px);
  overflow-y: auto;
  overflow-x: hidden;
  scrollbar-width: none;
}

/* previous/next over the grid the user came from */
.grid-nav {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-2);
  margin-bottom: var(--space-2);
}

.grid-nav-back {
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.grid-nav-steps {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  flex: none;
}

.grid-nav-pos {
  color: var(--text-secondary);
  font-size: 0.875rem;
  min-width: 5ch;
  text-align: center;
}

.media-detail-view {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  margin-bottom: var(--space-4);
}

.media-detail-image {
  max-width: 100%;
  object-fit: contain; /* Maintain aspect ratio */
  border-radius: var(--radius-lg);
  transition: transform var(--transition-normal) var(--easing-standard);
  width: 100%;
  cursor: pointer;
  max-height: calc(100vh - 280px);

}

.media-detail-image:hover {
  transform: scale(1.02);
}

.media-detail-video {
  width: 100%;
  border-radius: var(--radius-lg);
  max-height: calc(100vh - 280px);
}

.media-detail-sidebar {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: var(--space-6);
  overflow-y: auto;
  overflow-x: hidden;
  max-height: calc(100vh - 140px);
  padding-right: var(--space-2);
  /* thin, always-visible scrollbar instead of the default OS one, so it
     reads as "this column scrolls independently" rather than looking cut off */
  scrollbar-width: thin;
  scrollbar-color: var(--neutral-300) transparent;
}

.media-detail-sidebar::-webkit-scrollbar {
  width: 8px;
}

.media-detail-sidebar::-webkit-scrollbar-track {
  background: transparent;
}

.media-detail-sidebar::-webkit-scrollbar-thumb {
  background-color: var(--neutral-300);
  border-radius: 20px;
}

.media-detail-sidebar::-webkit-scrollbar-thumb:hover {
  background-color: var(--neutral-400);
}

/* Full size image in modal */
.fullsize-image-container {
  position: relative;
  width: 100%;
  height: 85vh;
  overflow: hidden;
  background-color: rgba(0, 0, 0, 0.8);
  display: flex;
  align-items: center;
  justify-content: center;
}

.fullsize-image {
  /* Initial state */
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
  cursor: grab;
}

.fullsize-image.panning {
  cursor: grabbing;
}

.fullsize-image.zoomed {
  /* Override contain when zoomed */
  object-fit: none;
}

/* Zoom controls */
.zoom-controls {
  position: absolute;
  bottom: var(--space-4);
  right: var(--space-4);
  display: flex;
  gap: var(--space-2);
  background-color: rgba(0, 0, 0, 0.6);
  padding: var(--space-2);
  border-radius: var(--radius-md);
}

.zoom-button {
  width: 40px;
  height: 40px;
  border-radius: 50%;
  background-color: var(--surface);
  color: var(--text-primary);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  font-size: 1.25rem;
  border: none;
  outline: none;
}

.zoom-button:hover {
  background-color: var(--primary-light);
  color: var(--text-inverse);
}

.zoom-level {
  color: white;
  padding: var(--space-2) var(--space-3);
  font-size: 0.875rem;
}

/* Responsive adjustments */
@media (max-width: 768px) {
  .media-detail-image {
    max-height: 70vh;
  }

  .fullsize-image-container {
    height: 75vh;
  }

  .zoom-controls {
    bottom: var(--space-2);
    right: var(--space-2);
  }

  .zoom-button {
    width: 36px;
    height: 36px;
  }
}

/* Skeleton loader */
.skeleton {
  background: linear-gradient(
    90deg,
    var(--neutral-200) 25%,
    var(--neutral-300) 50%,
    var(--neutral-200) 75%
  );
  background-size: 200% 100%;
  animation: skeleton-loading 1.5s infinite;
  border-radius: var(--radius-md);
  height: 1em;
}

@keyframes skeleton-loading {
  0% { background-position: -200% 0; }
  100% { background-position: 200% 0; }
}

/* Collection Selection Item */
.collection-item {
  padding: var(--space-3);
  border-bottom: 1px solid var(--border);
  display: flex;
  align-items: center;
  cursor: pointer;
  transition: background-color var(--transition-fast) var(--easing-standard);
}

.collection-item.selected {
  background-color: var(--primary-light);
  color: white;
}

.collection-item:not(.selected):hover {
  background-color: var(--neutral-50);
}

.collection-radio {
  margin-right: var(--space-3);
}

.collection-radio-outer {
  width: 18px;
  height: 18px;
  border-radius: 50%;
  border: 2px solid var(--neutral-400);
  display: flex;
  align-items: center;
  justify-content: center;
}

.collection-item.selected .collection-radio-outer {
  border-color: white;
}

.collection-radio-inner {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background-color: white;
}

.collection-info {
  flex: 1;
}

.collection-name {
  font-weight: 500;
}

.collection-meta {
  font-size: 0.875rem;
  color: var(--text-tertiary);
}

.collection-item.selected .collection-meta {
  color: rgba(255, 255, 255, 0.9);
}

.collection-item.error {
  padding: var(--space-3);
  border-bottom: 1px solid var(--border);
  color: var(--error);
}

.collection-item.loading {
  padding: var(--space-3);
  border-bottom: 1px solid var(--border);
}

/* Task Option Selection */
.task-options {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.task-option {
  padding: var(--space-3);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  display: flex;
  align-items: center;
  cursor: pointer;
  transition: all var(--transition-fast) var(--easing-standard);
}

.task-option.selected {
  background-color: var(--primary-light);
  color: white;
  border-color: var(--primary);
  box-shadow: 0 0 0 1px var(--primary);
}

.task-option:not(.selected):hover {
  background-color: var(--neutral-50);
  border-color: var(--neutral-300);
}

.task-radio {
  margin-right: var(--space-3);
}

.task-radio-outer {
  width: 18px;
  height: 18px;
  border-radius: 50%;
  border: 2px solid var(--neutral-400);
  display: flex;
  align-items: center;
  justify-content: center;
}

.task-option.selected .task-radio-outer {
  border-color: white;
}

.task-radio-inner {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background-color: white;
}

.task-icon {
  margin-right: var(--space-3);
  font-size: 1.25rem;
}

.task-info {
  flex: 1;
}

.task-name {
  font-weight: 500;
}

.task-description {
  font-size: 0.875rem;
  color: var(--text-tertiary);
}

.task-option.selected .task-description {
  color: rgba(255, 255, 255, 0.9);
}

/* Layout utilities */
.container {
  width: 60%;
  /* max-width: var(--container-width) */
  margin: 0 auto;
  /* top padding keeps content from sitting flush against the sticky app
     header; with-sticky pages override this since .sticky-header supplies
     its own top padding */
  padding: var(--space-6) var(--space-4) 0;
}

.container.with-sticky {
  padding-top: 0;
}

/* Responsive media grid */
.media-grid {
  display: grid;
  gap: var(--space-4);
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
}

/* compact density (GridDensityMenu): smaller minimum column width and a
   slimmer info strip, so roughly one more column and row fit on screen */
.media-grid.compact {
  gap: var(--space-3);
  grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
}

/* flatter crop than the default 4:3 -- cards are ~17% shorter regardless of how
   many columns fit (object-fit: cover crops rather than squashes) */
.media-grid.compact .media-card-image {
  aspect-ratio: 16 / 10;
}

.media-grid.compact .media-card-info {
  padding: var(--space-2);
}

.media-grid.compact .media-card-info .date {
  font-size: 0.75rem;
  margin-bottom: 0;
}

.media-grid.compact .media-card-info .note {
  font-size: 0.875rem;
  -webkit-line-clamp: 1;
}

/* GridDensityMenu: icon button + popover in the page header */
.grid-density-menu {
  position: relative;
  display: inline-flex;
}

.icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  padding: 0;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background-color: var(--surface);
  color: var(--text-secondary);
  cursor: pointer;
  transition: background-color var(--transition-fast) var(--easing-standard),
              color var(--transition-fast) var(--easing-standard);
}

.icon-btn:hover,
.icon-btn[aria-expanded="true"] {
  background-color: var(--neutral-100);
  color: var(--text-primary);
}

.icon-btn:focus-visible,
.menu-item:focus-visible {
  outline: 2px solid var(--primary);
  outline-offset: 2px;
}

.menu-backdrop {
  position: fixed;
  inset: 0;
  z-index: 20;
}

.menu-popover {
  position: absolute;
  top: calc(100% + var(--space-1));
  right: 0;
  z-index: 21;
  min-width: 160px;
  padding: var(--space-1);
  background-color: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  box-shadow: var(--shadow-md);
}

.menu-label {
  padding: var(--space-1) var(--space-2);
  font-size: 0.75rem;
  color: var(--text-tertiary);
}

.menu-item {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  width: 100%;
  padding: var(--space-2);
  border: none;
  border-radius: var(--radius-sm);
  background: none;
  color: var(--text-primary);
  font-size: 0.875rem;
  text-align: left;
  cursor: pointer;
}

.menu-item:hover {
  background-color: var(--neutral-100);
}

.menu-item-check {
  display: inline-block;
  width: 1em;
  color: var(--primary);
}

@media (max-width: 640px) {
  .media-grid {
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: var(--space-2);
  }

  .media-grid.compact {
    grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
  }
}

/* Table styles */
.table-container {
  width: 100%;
  overflow-x: auto;
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-sm);
}

table {
  width: 100%;
  border-collapse: collapse;
}

thead tr {
  background-color: var(--primary);
  color: white;
}

th {
  padding: var(--space-3);
  text-align: left;
  font-weight: 500;
}

tbody tr {
  border-bottom: 1px solid var(--border);
}

tbody tr:nth-child(even) {
  background-color: var(--neutral-50);
}

tbody tr:hover {
  background-color: var(--neutral-100);
}

td {
  padding: var(--space-3);
}

/* Modal styles */

/* lock background scrolling while a modal is open */
body:has(.modal-overlay) {
  overflow: hidden;
}

.modal-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background-color: rgba(0, 0, 0, 0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 50;
  animation: fade-in var(--transition-normal) var(--easing-standard);
}

.modal-content {
  background-color: var(--surface);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-lg);
  /* fill up to the size's max-width (set inline), keeping a margin on narrow screens;
     without a width the modal shrinks to its content */
  width: calc(100% - 2 * var(--space-4));
  max-width: 90%;
  max-height: 90%;
  overflow: auto;
  animation: slide-up var(--transition-normal) var(--easing-standard);
}

/* focused programmatically on open so Esc/Tab work immediately; only show
   the ring if the user actually navigates with the keyboard afterward */
.modal-content:focus {
  outline: none;
}

.modal-content:focus-visible {
  outline: 2px solid var(--primary);
  outline-offset: 2px;
}

.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-4);
  padding: var(--space-4) var(--space-6);
  border-bottom: 1px solid var(--border);
}

.modal-body {
  padding: var(--space-5) var(--space-6);
}

.modal-footer {
  padding: var(--space-4) var(--space-6);
  border-top: 1px solid var(--border);
  display: flex;
  justify-content: space-between;
  align-items: center;
}

/* the modal's close button: a square icon button with hover and focus states */
.btn-close {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 36px;
  height: 36px;
  padding: 0;
  border: 1px solid transparent;
  border-radius: var(--radius-md);
  background-color: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  transition: background-color var(--transition-fast) var(--easing-standard),
              color var(--transition-fast) var(--easing-standard),
              border-color var(--transition-fast) var(--easing-standard);
}

.btn-close:hover {
  background-color: var(--surface-raised);
  border-color: var(--border);
  color: var(--text-primary);
}

.btn-close:active {
  transform: scale(0.95);
}

.btn-close:focus-visible {
  outline: 2px solid var(--primary);
  outline-offset: 2px;
}

.btn-close svg {
  width: 20px;
  height: 20px;
}

.modal-buttons {
  display: flex;
  justify-content: flex-end;
  gap: var(--space-4);
}

/* animations */
@keyframes fade-in {
  from { opacity: 0; }
  to { opacity: 1; }
}

@keyframes slide-up {
  from { transform: translateY(20px); opacity: 0; }
  to { transform: translateY(0); opacity: 1; }
}

/* Search bar */
.search-bar {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  margin-bottom: var(--space-6);
  background-color: var(--surface);
  padding: var(--space-3);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-sm);
}

.search-input {
  flex: 1;
  flex-grow: 1;
  margin-right: var(--space-2);
}

/* Query bar: typed field:value text, chips, completions and parse issues */
.search-bar { flex-wrap: wrap; }

.query-form {
  flex: 1;
  display: flex;
  align-items: center;
  gap: var(--space-2);
}

.query-input-wrap { position: relative; }

.query-suggestions {
  position: absolute;
  top: calc(100% + var(--space-1));
  left: 0;
  right: 0;
  z-index: 30;
  list-style: none;
  background-color: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  box-shadow: var(--shadow-md);
  overflow: hidden;
}

.query-suggestion {
  display: flex;
  align-items: baseline;
  gap: var(--space-3);
  padding: var(--space-2) var(--space-3);
  cursor: pointer;
}

.query-suggestion:hover,
.query-suggestion.active { background-color: var(--neutral-100); }

.query-suggestion.active { box-shadow: inset 3px 0 0 var(--primary); }

.query-suggestion-title { font-weight: 600; color: var(--text-primary); }

.query-suggestion-help {
  flex: 1;
  font-size: 0.875rem;
  color: var(--text-secondary);
}

.query-suggestion-example {
  font-size: 0.8125rem;
  color: var(--text-tertiary);
}

.query-chips,
.query-issues,
.query-help { flex-basis: 100%; }

.query-chips {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}

.query-chip {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  padding: var(--space-1) var(--space-1) var(--space-1) var(--space-3);
  background-color: var(--neutral-100);
  border: 1px solid var(--border);
  border-radius: var(--radius-full);
  font-size: 0.875rem;
  color: var(--text-primary);
}

.query-chip-remove {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 20px;
  height: 20px;
  padding: 0;
  background: none;
  border: none;
  border-radius: var(--radius-full);
  color: var(--text-tertiary);
  font-size: 1rem;
  line-height: 1;
  cursor: pointer;
  transition: background-color var(--transition-fast) var(--easing-standard);
}

.query-chip-remove:hover {
  background-color: var(--neutral-300);
  color: var(--text-primary);
}

.query-issues {
  list-style: none;
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
}

.query-issue {
  padding-left: var(--space-2);
  border-left: 3px solid var(--warning);
  font-size: 0.875rem;
  color: var(--text-secondary);
}

.query-help {
  padding: var(--space-3);
  background-color: var(--neutral-50);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  font-size: 0.875rem;
  color: var(--text-secondary);
}

.query-help-intro { margin-bottom: var(--space-2); }

.query-help-table { width: 100%; border-collapse: collapse; }

.query-help-table th,
.query-help-table td {
  padding: var(--space-1) var(--space-3) var(--space-1) 0;
  text-align: left;
  vertical-align: top;
}

.query-help-table th { color: var(--text-primary); font-weight: 600; }

/* the filter builder in the advanced tab */
.filter-builder-row {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-3);
  align-items: flex-end;
}

.filter-builder-row .form-group { flex: 1; min-width: 140px; margin-bottom: 0; }

.filter-builder-error { margin-top: var(--space-2); color: var(--error); font-size: 0.875rem; }

/* the header's search box: opens the palette.  sits between the logo and the nav links */
.header-search {
  flex: 1 1 auto;
  max-width: 360px;
  min-width: 0;
  margin: 0 var(--space-4);
  display: flex;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-2) var(--space-3);
  font: inherit;
  font-size: 0.875rem;
  color: var(--text-tertiary);
  background-color: var(--neutral-50);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  cursor: text;
  text-align: left;
  transition: border-color var(--transition-fast) var(--easing-standard),
              background-color var(--transition-fast) var(--easing-standard);
}
.header-search:hover { border-color: var(--neutral-300); background-color: var(--surface); }
.header-search:focus-visible { outline: 2px solid var(--primary); outline-offset: 2px; }
.header-search-icon { flex: none; }
.header-search-text { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
@media (max-width: 768px) {
  .header-search { flex: none; margin: 0 var(--space-2); padding: var(--space-2); cursor: pointer; }
  .header-search-text { display: none; }
}

/* the ⌘K search palette (components/palette.rs): a panel near the top of the screen with
   the box, a hint line and grouped results; the active row follows the arrow keys */
.palette-overlay {
  position: fixed;
  inset: 0;
  background-color: rgba(0, 0, 0, 0.45);
  display: flex;
  justify-content: center;
  align-items: flex-start;
  padding: 12vh var(--space-4) var(--space-4);
  z-index: 60;
  animation: fade-in var(--transition-normal) var(--easing-standard);
}
.palette-panel {
  width: 100%;
  max-width: 640px;
  background-color: var(--surface);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-lg);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}
.palette-input {
  font: inherit;
  font-size: 1.125rem;
  padding: var(--space-4);
  border: none;
  border-bottom: 1px solid var(--border);
  outline: none;
  background: transparent;
  color: var(--text-primary);
}
.palette-hint {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1);
  padding: var(--space-2) var(--space-4);
  font-size: 0.8125rem;
  color: var(--text-tertiary);
  border-bottom: 1px solid var(--border);
}
.palette-hint code { font-size: 0.8125rem; }
.palette-keys { margin-left: auto; }
.palette-list { max-height: 60vh; overflow-y: auto; padding: var(--space-1) 0; }
.palette-heading {
  padding: var(--space-3) var(--space-4) var(--space-1);
  font-size: 0.75rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--text-tertiary);
}
.palette-row {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: var(--space-2) var(--space-4);
  cursor: pointer;
}
.palette-row.active { background-color: var(--background); box-shadow: inset 3px 0 0 var(--primary); }
.palette-thumb {
  flex: none;
  width: 40px;
  height: 40px;
  border-radius: var(--radius-md);
  object-fit: cover;
  background-color: var(--background);
}
.palette-text { min-width: 0; }
.palette-title, .palette-subtitle { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.palette-title { color: var(--text-primary); }
.palette-subtitle { font-size: 0.8125rem; color: var(--text-tertiary); }
.palette-see-all { font-size: 0.875rem; color: var(--primary); padding-left: calc(var(--space-4) + 40px + var(--space-3)); }
.palette-note { padding: var(--space-2) var(--space-4); font-size: 0.875rem; color: var(--text-tertiary); }
@media (max-width: 768px) {
  .palette-overlay { padding-top: var(--space-4); }
  .palette-keys { display: none; }
}

/* the values picker (GetSlugs): a filter box, the picked values as chips, and a scrolling
   list of the values in the user's data with how many records carry each */
.slug-picker { display: flex; flex-direction: column; gap: var(--space-2); }
/* the picker takes the builder row's full width, so "Add filter" wraps below it */
.filter-builder-row .form-group:has(.slug-picker) { flex-basis: 100%; }
.slug-picked { display: flex; flex-wrap: wrap; gap: var(--space-1); }
.slug-options {
  max-height: 220px;
  overflow-y: auto;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background-color: var(--surface);
  padding: var(--space-1) 0;
}
.slug-option {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-1) var(--space-3);
  cursor: pointer;
  font-size: 0.875rem;
}
.slug-option:hover { background-color: var(--background); }
.slug-value { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.slug-count { color: var(--text-tertiary); font-variant-numeric: tabular-nums; }
.slug-empty { display: block; padding: var(--space-2) var(--space-3); color: var(--text-tertiary); font-size: 0.875rem; }

/* the big header block of a page: normal flow, so it simply scrolls away.  only
   the search row below stays pinned */
.page-hero {
  padding-top: var(--space-4);
}

/* the compact title lives inside the pinned row but is out of the layout until
   the hero has scrolled away, so the row is the same height either way */
.search-title,
.search-count {
  display: none;
}

/* "loaded/total" beside the compact title, replacing the long result count */
.sticky-header.compact .search-count {
  display: block;
  flex: none;
  white-space: nowrap;
  color: var(--text-tertiary);
  font-variant-numeric: tabular-nums;
}

/* the result count gives way to the title once the big header is gone */
.sticky-header.compact .search-status {
  display: none;
}

.sticky-header.compact .search-title {
  display: block;
  flex: 0 1 auto;
  max-width: 14ch;
  min-width: 0;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.sticky-header {
  position: sticky;
  /* sticks just below the app header once the page (not an inner box)
     scrolls -- see .scrollable-content */
  top: var(--header-height);
  z-index: 5;
  background-color: var(--background);
  padding-top: var(--space-2);
}

/* nothing in the pinned row may wrap, or showing the compact title would make it taller */
.sticky-header .search-actions {
  flex: none;
  white-space: nowrap;
}

.sticky-header .search-actions label {
  white-space: nowrap;
}

.sticky-header .search-bar form {
  min-width: 0;
}

.sticky-header .search-bar {
  margin-bottom: var(--space-2);
  padding: var(--space-2) var(--space-3);
}

@media (max-width: 768px) {
  .container {
    width: 100%;
  }

  /* too narrow for one line: the search form gets its own, with the actions below it.
     no title and no counts, so the row is the same height before and after scrolling */
  .sticky-header .search-title,
  .sticky-header .search-count,
  .sticky-header .search-status {
    display: none !important;
  }

  .sticky-header .query-form {
    flex-basis: 100%;
  }

  .sticky-header .search-input {
    min-width: 0;
    margin-right: 0;
  }
}

/* Sidebar Styles */
.sidebar {
  position: fixed;
  top: var(--header-height);
  right: 0;
  height: calc(100vh - var(--header-height));
  width: 20%;
  min-width: 280px;
  max-width: 400px;
  background-color: var(--surface);
  box-shadow: -4px 0 12px rgba(0, 0, 0, 0.1);
  transform: translateX(100%);
  transition: transform var(--transition-normal) var(--easing-standard);
  z-index: 40;
  display: flex;
  flex-direction: column;
}

.sidebar-open {
  transform: translateX(0);
}

.sidebar-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background-color: rgba(0, 0, 0, 0.3);
  z-index: 35;
  animation: fade-in var(--transition-fast) var(--easing-standard);
  cursor: pointer;
}

.sidebar-close {
  position: absolute;
  top: var(--space-3);
  right: var(--space-3);
  width: 32px;
  height: 32px;
  border-radius: var(--radius-md);
  background-color: transparent;
  border: none;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 1.5rem;
  color: var(--text-secondary);
  transition: background-color var(--transition-fast) var(--easing-standard),
              color var(--transition-fast) var(--easing-standard);
  z-index: 1;
}

.sidebar-close:hover {
  background-color: var(--neutral-100);
  color: var(--text-primary);
}

.sidebar-body {
  flex: 1;
  overflow-y: auto;
  padding: var(--space-6) var(--space-4) var(--space-4);
  scrollbar-width: thin;
  scrollbar-color: var(--neutral-300) transparent;
}

.sidebar-body::-webkit-scrollbar {
  width: 6px;
}

.sidebar-body::-webkit-scrollbar-track {
  background: transparent;
}

.sidebar-body::-webkit-scrollbar-thumb {
  background-color: var(--neutral-300);
  border-radius: 20px;
}

.sidebar-empty {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  color: var(--text-tertiary);
  font-style: italic;
}

.sidebar-content {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  /* fill the sidebar so .sidebar-body, not the page, is what scrolls */
  flex: 1;
  min-height: 0;
}

.sidebar-body {
  min-height: 0;
}

/* the Collection Labels search: the tab's text and colored list scroll away under it,
   and the matching collections scroll as one long list below it */
.collection-color-search {
  position: sticky;
  /* sticky stops at .sidebar-body's padding edge; this pulls it flush with the top */
  top: calc(-1 * var(--space-6));
  z-index: 1;
  margin: 0 calc(-1 * var(--space-4));
  padding: var(--space-2) var(--space-4);
  background-color: var(--surface);
}

.sidebar-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-4);
  border-bottom: 1px solid var(--border);
}

.sidebar-title {
  font-size: 1.25rem;
  font-weight: 600;
  color: var(--text-primary);
  margin: 0;
}

/* ── Reusable advanced-tab utilities ── */

/* Light-background info/help box used in advanced sidebar tabs */
.info-box {
  padding: var(--space-3);
  background-color: var(--neutral-50);
  border-radius: var(--radius-md);
}

.info-box p {
  margin: 0;
  color: var(--text-secondary);
}

.info-box p + p {
  margin-top: var(--space-2);
  color: var(--text-tertiary);
}

/* Sub-section heading inside sidebar/advanced tabs */
.tab-section-title {
  margin-bottom: var(--space-3);
  font-size: 1rem;
  font-weight: 500;
  color: var(--text-primary);
}

/* Selection count / summary strip */
.summary-box {
  margin-top: var(--space-4);
  padding: var(--space-3);
  background-color: var(--neutral-50);
  border-radius: var(--radius-md);
}

.summary-box p {
  margin: 0;
  color: var(--text-secondary);
  font-weight: 500;
}

/* Inline async status text in modal footers (e.g. "Saving...", "Error: ...") */
.status-message {
  font-size: 0.875rem;
  color: var(--primary);
}

/* Validation/help text under form-group inputs */
.form-error {
  color: var(--error);
  font-size: 0.875rem;
  margin-top: 0.25rem;
}

.form-help {
  color: var(--text-tertiary);
  font-size: 0.875rem;
  margin-top: 0.25rem;
}

/* "Are you sure?" confirmation modal body text */
.confirmation-message {
  margin-bottom: var(--space-4);
}

/* Callout used for destructive-action caveats in confirmation modals */
.warning-message {
  padding: var(--space-3);
  background-color: rgba(239, 68, 68, 0.1);
  border-left: 3px solid var(--error);
  border-radius: var(--radius-md);
  color: var(--text-secondary);
}
"#;
