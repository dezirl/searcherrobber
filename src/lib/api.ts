import { invoke } from "@tauri-apps/api/core";

// ---- Types (mirrors src-tauri/src db/models.rs, prefs.rs, ai/mod.rs) ----

export interface SearchPrefs {
  keywords: string;
  exclude_keywords: string;
  hh_area: string | null;
  hh_salary_floor: number | null;
  hh_experience: string | null;
  hh_employment: string | null;
  hh_schedule: string | null;
  hh_enabled: boolean;
  habr_enabled: boolean;
  max_applications_per_day: number;
  match_threshold: number;
  poll_interval_minutes: number;
}

export interface AiSettingsView {
  kind: "ollama" | "openai_compat" | "unset";
  ollama_base_url: string;
  ollama_model: string;
  openai_base_url: string;
  openai_model: string;
  has_api_key: boolean;
}

export interface AiSettingsInput {
  kind: string;
  ollama_base_url: string;
  ollama_model: string;
  openai_base_url: string;
  openai_model: string;
  api_key?: string | null;
}

export interface GeneratedLetter {
  match_score: number;
  reasoning: string;
  cover_letter: string;
}

export interface HhStatusView {
  connected: boolean;
  has_client_credentials: boolean;
  name: string | null;
}

export interface Job {
  id: string;
  source: "hh" | "habr";
  external_id: string;
  title: string;
  company: string | null;
  url: string;
  description: string | null;
  salary: string | null;
  scraped_at: string;
}

export interface Application {
  id: string;
  job_id: string;
  status: string;
  cover_letter: string | null;
  match_score: number | null;
  applied_at: string | null;
  error: string | null;
  created_at: string;
}

export interface ApplicationWithJob extends Application {
  title: string;
  company: string | null;
  url: string;
  source: string;
}

export interface ActivityLogEntry {
  id: string;
  ts: string;
  level: string;
  message: string;
}

// ---- Settings ----
export const getSearchPrefs = () => invoke<SearchPrefs>("get_search_prefs");
export const saveSearchPrefs = (prefs: SearchPrefs) => invoke<void>("save_search_prefs", { prefs });

// ---- AI ----
export const getAiSettings = () => invoke<AiSettingsView>("get_ai_settings");
export const saveAiSettings = (input: AiSettingsInput) => invoke<void>("save_ai_settings", { input });
export const testAiGeneration = (args: {
  resumeText: string;
  vacancyTitle: string;
  company: string;
  vacancyText: string;
}) =>
  invoke<GeneratedLetter>("test_ai_generation", {
    resumeText: args.resumeText,
    vacancyTitle: args.vacancyTitle,
    company: args.company,
    vacancyText: args.vacancyText,
  });

// ---- hh.ru ----
export const hhGetStatus = () => invoke<HhStatusView>("hh_get_status");
export const hhSaveClientCredentials = (clientId: string, clientSecret: string) =>
  invoke<void>("hh_save_client_credentials", { clientId, clientSecret });
export const hhConnect = () => invoke<HhStatusView>("hh_connect");
export const hhDisconnect = () => invoke<void>("hh_disconnect");
export const hhImportFirstResume = () => invoke<string>("hh_import_first_resume");
export const hhSearchNow = () => invoke<Job[]>("hh_search_now");
export const applyToJobHh = (jobId: string, coverLetter: string, matchScore?: number) =>
  invoke<Application>("apply_to_job_hh", { jobId, coverLetter, matchScore: matchScore ?? null });

// ---- Habr ----
export const habrOpenLogin = () => invoke<void>("habr_open_login");
export const habrGetStatus = () => invoke<boolean>("habr_get_status");
export const habrSearchNow = () => invoke<Job[]>("habr_search_now");
export const applyToJobHabr = (jobId: string, coverLetter: string, matchScore?: number) =>
  invoke<Application>("apply_to_job_habr", { jobId, coverLetter, matchScore: matchScore ?? null });

// ---- Jobs (generic) ----
export const listJobs = (source?: string) => invoke<Job[]>("list_jobs", { source: source ?? null });
export const generateCoverLetterForJob = (jobId: string) =>
  invoke<GeneratedLetter>("generate_cover_letter_for_job", { jobId });

// ---- Resume ----
export const getResumeText = () => invoke<string>("get_resume_text");
export const saveResumeText = (text: string) => invoke<void>("save_resume_text", { text });

// ---- Applications / Logs ----
export const listApplications = () => invoke<ApplicationWithJob[]>("list_applications");
export const listActivityLog = (limit?: number) => invoke<ActivityLogEntry[]>("list_activity_log", { limit: limit ?? null });

// ---- Scheduler ----
export const startAutopilot = () => invoke<void>("start_autopilot");
export const stopAutopilot = () => invoke<void>("stop_autopilot");
export const getAutopilotStatus = () => invoke<boolean>("get_autopilot_status");
