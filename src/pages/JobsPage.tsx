import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  applyToJobHabr,
  applyToJobHh,
  generateCoverLetterForJob,
  GeneratedLetter,
  habrSearchNow,
  hhSearchNow,
  Job,
  listJobs,
} from "../lib/api";

export default function JobsPage() {
  const qc = useQueryClient();
  const { data: jobs = [] } = useQuery({ queryKey: ["jobs"], queryFn: () => listJobs() });
  const [error, setError] = useState<string | null>(null);
  const [expandedJobId, setExpandedJobId] = useState<string | null>(null);

  const searchHh = useMutation({
    mutationFn: () => hhSearchNow(),
    onSuccess: () => {
      setError(null);
      qc.invalidateQueries({ queryKey: ["jobs"] });
    },
    onError: (e) => setError(String(e)),
  });

  const searchHabr = useMutation({
    mutationFn: () => habrSearchNow(),
    onSuccess: () => {
      setError(null);
      qc.invalidateQueries({ queryKey: ["jobs"] });
    },
    onError: (e) => setError(String(e)),
  });

  return (
    <div>
      <h1 className="page-title">Вакансии</h1>
      <p className="page-subtitle">Ручной поиск и тестовый отклик. Автопилот делает то же самое сам — см. Дашборд.</p>

      <div className="card">
        <div className="field-row">
          <button onClick={() => searchHh.mutate()} disabled={searchHh.isPending}>
            {searchHh.isPending ? "Ищу на hh.ru..." : "Искать на hh.ru"}
          </button>
          <button onClick={() => searchHabr.mutate()} disabled={searchHabr.isPending}>
            {searchHabr.isPending ? "Ищу на Habr..." : "Искать на Habr Career"}
          </button>
        </div>
        {error && <p className="error-text">{error}</p>}
      </div>

      <div className="card">
        <table>
          <thead>
            <tr>
              <th>Источник</th>
              <th>Вакансия</th>
              <th>Компания</th>
              <th>Зарплата</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {jobs.map((job) => (
              <JobRow key={job.id} job={job} expanded={expandedJobId === job.id} onToggle={() => setExpandedJobId(expandedJobId === job.id ? null : job.id)} />
            ))}
            {jobs.length === 0 && (
              <tr>
                <td colSpan={5} className="muted">
                  Пока пусто — запустите поиск выше.
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}

function JobRow({ job, expanded, onToggle }: { job: Job; expanded: boolean; onToggle: () => void }) {
  const [letter, setLetter] = useState<GeneratedLetter | null>(null);
  const [applyResult, setApplyResult] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const generate = useMutation({
    mutationFn: () => generateCoverLetterForJob(job.id),
    onSuccess: (l) => {
      setError(null);
      setLetter(l);
    },
    onError: (e) => setError(String(e)),
  });

  const apply = useMutation({
    mutationFn: () => {
      if (!letter) throw new Error("Сначала сгенерируйте письмо");
      return job.source === "hh"
        ? applyToJobHh(job.id, letter.cover_letter, letter.match_score)
        : applyToJobHabr(job.id, letter.cover_letter, letter.match_score);
    },
    onSuccess: (app) => {
      setError(null);
      setApplyResult(`Статус: ${app.status}${app.error ? ` — ${app.error}` : ""}`);
    },
    onError: (e) => setError(String(e)),
  });

  return (
    <>
      <tr>
        <td>{job.source === "hh" ? "hh.ru" : "Habr"}</td>
        <td>
          <a href={job.url} target="_blank" rel="noreferrer">
            {job.title}
          </a>
        </td>
        <td>{job.company ?? "—"}</td>
        <td>{job.salary ?? "—"}</td>
        <td>
          <button className="secondary" onClick={onToggle}>
            {expanded ? "Скрыть" : "Открыть"}
          </button>
        </td>
      </tr>
      {expanded && (
        <tr>
          <td colSpan={5}>
            <div style={{ padding: "8px 0" }}>
              {job.description && <p style={{ whiteSpace: "pre-wrap" }}>{job.description.slice(0, 800)}</p>}
              <div className="field-row" style={{ marginBottom: 8 }}>
                <button onClick={() => generate.mutate()} disabled={generate.isPending}>
                  {generate.isPending ? "Генерирую..." : "Сгенерировать письмо"}
                </button>
                <button onClick={() => apply.mutate()} disabled={apply.isPending || !letter} className="secondary">
                  {apply.isPending ? "Отправляю..." : "Откликнуться (тест)"}
                </button>
              </div>
              {letter && (
                <div>
                  <p>
                    <strong>Match score:</strong> {letter.match_score} — {letter.reasoning}
                  </p>
                  <textarea
                    style={{ width: "100%", minHeight: 140 }}
                    value={letter.cover_letter}
                    onChange={(e) => setLetter({ ...letter, cover_letter: e.target.value })}
                  />
                </div>
              )}
              {applyResult && <p className="success-text">{applyResult}</p>}
              {error && <p className="error-text">{error}</p>}
            </div>
          </td>
        </tr>
      )}
    </>
  );
}
