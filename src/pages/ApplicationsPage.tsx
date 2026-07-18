import { useQuery } from "@tanstack/react-query";
import { listApplications } from "../lib/api";

const STATUS_LABELS: Record<string, string> = {
  applied: "Отправлено",
  failed: "Ошибка",
  skipped_low_score: "Пропущено (низкий score)",
  needs_manual_review: "Требует проверки",
};

export default function ApplicationsPage() {
  const { data: applications = [] } = useQuery({ queryKey: ["applications"], queryFn: listApplications });

  return (
    <div>
      <h1 className="page-title">Отклики</h1>
      <p className="page-subtitle">История всех откликов — отправленных автопилотом и вручную.</p>
      <div className="card">
        <table>
          <thead>
            <tr>
              <th>Дата</th>
              <th>Источник</th>
              <th>Вакансия</th>
              <th>Score</th>
              <th>Статус</th>
            </tr>
          </thead>
          <tbody>
            {applications.map((app) => (
              <tr key={app.id}>
                <td className="muted">{new Date(app.created_at).toLocaleString()}</td>
                <td>{app.source === "hh" ? "hh.ru" : "Habr"}</td>
                <td>
                  <a href={app.url} target="_blank" rel="noreferrer">
                    {app.title}
                  </a>
                  <div className="muted">{app.company}</div>
                </td>
                <td>{app.match_score ?? "—"}</td>
                <td>
                  <span
                    className={
                      "status-pill " +
                      (app.status === "applied"
                        ? "status-pill--ok"
                        : app.status === "failed"
                          ? "status-pill--off"
                          : "status-pill--warn")
                    }
                  >
                    {STATUS_LABELS[app.status] ?? app.status}
                  </span>
                  {app.error && <div className="error-text">{app.error}</div>}
                </td>
              </tr>
            ))}
            {applications.length === 0 && (
              <tr>
                <td colSpan={5} className="muted">
                  Пока откликов нет.
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
