import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  getAutopilotStatus,
  hhGetStatus,
  habrGetStatus,
  listActivityLog,
  listApplications,
  startAutopilot,
  stopAutopilot,
} from "../lib/api";

export default function DashboardPage() {
  const qc = useQueryClient();
  const { data: running } = useQuery({ queryKey: ["autopilot-status"], queryFn: getAutopilotStatus });
  const { data: hhStatus } = useQuery({ queryKey: ["hh-status"], queryFn: hhGetStatus });
  const { data: habrLoggedIn } = useQuery({ queryKey: ["habr-status"], queryFn: habrGetStatus });
  const { data: applications = [] } = useQuery({ queryKey: ["applications"], queryFn: listApplications });
  const { data: initialLog = [] } = useQuery({ queryKey: ["activity-log"], queryFn: () => listActivityLog(50) });

  const [feed, setFeed] = useState<string[]>([]);

  useEffect(() => {
    setFeed(initialLog.map((e) => `[${new Date(e.ts).toLocaleTimeString()}] ${e.message}`));
  }, [initialLog]);

  useEffect(() => {
    const unlistenActivity = listen<string>("autopilot:activity", (event) => {
      setFeed((prev) => [`[${new Date().toLocaleTimeString()}] ${event.payload}`, ...prev].slice(0, 200));
    });
    const unlistenStatus = listen<boolean>("autopilot:status", () => {
      qc.invalidateQueries({ queryKey: ["autopilot-status"] });
    });
    return () => {
      unlistenActivity.then((f) => f());
      unlistenStatus.then((f) => f());
    };
  }, [qc]);

  const start = useMutation({
    mutationFn: () => startAutopilot(),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["autopilot-status"] }),
  });
  const stop = useMutation({
    mutationFn: () => stopAutopilot(),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["autopilot-status"] }),
  });

  const todayCount = applications.filter((a) => {
    const created = new Date(a.created_at);
    const now = new Date();
    return created.toDateString() === now.toDateString() && a.status === "applied";
  }).length;

  const canStart = hhStatus?.connected || habrLoggedIn;

  return (
    <div>
      <h1 className="page-title">Дашборд</h1>
      <p className="page-subtitle">Полный автопилот: поиск, генерация писем и отклики без подтверждения на каждую вакансию.</p>

      <div className="stat-grid">
        <div className="stat-box">
          <div className="stat-value">{todayCount}</div>
          <div className="stat-label">Откликов сегодня</div>
        </div>
        <div className="stat-box">
          <div className="stat-value">{applications.length}</div>
          <div className="stat-label">Всего откликов</div>
        </div>
        <div className="stat-box">
          <div className="stat-value">{running ? "Работает" : "Остановлен"}</div>
          <div className="stat-label">Статус автопилота</div>
        </div>
      </div>

      <div className="card">
        <h2>Автопилот</h2>
        {!canStart && (
          <p className="error-text">
            Подключите hh.ru и/или Habr Career в настройках, прежде чем запускать автопилот.
          </p>
        )}
        <div className="field-row">
          <button onClick={() => start.mutate()} disabled={running || start.isPending || !canStart}>
            Запустить
          </button>
          <button className="danger" onClick={() => stop.mutate()} disabled={!running || stop.isPending}>
            Остановить
          </button>
        </div>
      </div>

      <div className="card">
        <h2>Журнал активности</h2>
        <div className="activity-feed">
          {feed.map((line, i) => (
            <div key={i} className="activity-item">
              {line}
            </div>
          ))}
          {feed.length === 0 && <p className="muted">Пока пусто.</p>}
        </div>
      </div>
    </div>
  );
}
