import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  AiSettingsInput,
  getAiSettings,
  getSearchPrefs,
  habrGetStatus,
  habrOpenLogin,
  hhConnect,
  hhDisconnect,
  hhGetStatus,
  hhSaveClientCredentials,
  saveAiSettings,
  saveSearchPrefs,
  SearchPrefs,
  testAiGeneration,
} from "../lib/api";

export default function SettingsPage() {
  return (
    <div>
      <h1 className="page-title">Настройки</h1>
      <p className="page-subtitle">ИИ-провайдер, подключение hh.ru и Habr Career, параметры поиска.</p>
      <AiSettingsCard />
      <HhSettingsCard />
      <HabrSettingsCard />
      <SearchPrefsCard />
    </div>
  );
}

function AiSettingsCard() {
  const qc = useQueryClient();
  const { data } = useQuery({ queryKey: ["ai-settings"], queryFn: getAiSettings });
  const [form, setForm] = useState<AiSettingsInput | null>(null);
  const [testResult, setTestResult] = useState<string | null>(null);
  const [testError, setTestError] = useState<string | null>(null);

  const current = form ?? (data ? { ...data, api_key: "" } : null);

  const save = useMutation({
    mutationFn: (input: AiSettingsInput) => saveAiSettings(input),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["ai-settings"] }),
  });

  const test = useMutation({
    mutationFn: () =>
      testAiGeneration({
        resumeText: "Backend-разработчик, 3 года опыта с Python и PostgreSQL.",
        vacancyTitle: "Python-разработчик",
        company: "ООО Тест",
        vacancyText: "Ищем Python-разработчика со знанием Django и PostgreSQL.",
      }),
    onSuccess: (r) => {
      setTestError(null);
      setTestResult(`Score: ${r.match_score}. ${r.reasoning}\n\n${r.cover_letter}`);
    },
    onError: (e) => {
      setTestResult(null);
      setTestError(String(e));
    },
  });

  if (!current) return <div className="card">Загрузка...</div>;

  const update = (patch: Partial<AiSettingsInput>) => setForm({ ...current, ...patch });

  return (
    <div className="card">
      <h2>ИИ-провайдер</h2>
      <div className="field">
        <label>Провайдер</label>
        <select value={current.kind} onChange={(e) => update({ kind: e.target.value })}>
          <option value="unset">Не выбран</option>
          <option value="ollama">Ollama (локально)</option>
          <option value="openai_compat">Внешний API (OpenAI-совместимый)</option>
        </select>
      </div>

      {current.kind === "ollama" && (
        <div className="field-row">
          <div className="field">
            <label>Ollama base URL</label>
            <input
              type="text"
              value={current.ollama_base_url}
              placeholder="http://localhost:11434"
              onChange={(e) => update({ ollama_base_url: e.target.value })}
            />
          </div>
          <div className="field">
            <label>Модель</label>
            <input
              type="text"
              value={current.ollama_model}
              placeholder="qwen2.5"
              onChange={(e) => update({ ollama_model: e.target.value })}
            />
          </div>
        </div>
      )}

      {current.kind === "openai_compat" && (
        <>
          <div className="field-row">
            <div className="field">
              <label>Base URL</label>
              <input
                type="text"
                value={current.openai_base_url}
                placeholder="https://api.openai.com/v1"
                onChange={(e) => update({ openai_base_url: e.target.value })}
              />
            </div>
            <div className="field">
              <label>Модель</label>
              <input
                type="text"
                value={current.openai_model}
                placeholder="gpt-4o-mini"
                onChange={(e) => update({ openai_model: e.target.value })}
              />
            </div>
          </div>
          <div className="field">
            <label>API-ключ {data?.has_api_key ? "(уже сохранён — оставьте пустым чтобы не менять)" : ""}</label>
            <input
              type="password"
              value={current.api_key ?? ""}
              placeholder={data?.has_api_key ? "••••••••" : "sk-..."}
              onChange={(e) => update({ api_key: e.target.value })}
            />
          </div>
        </>
      )}

      <div className="field-row" style={{ alignItems: "center" }}>
        <button onClick={() => save.mutate(current)} disabled={save.isPending}>
          Сохранить
        </button>
        <button className="secondary" onClick={() => test.mutate()} disabled={test.isPending}>
          {test.isPending ? "Генерация..." : "Тест генерации"}
        </button>
      </div>
      {save.isSuccess && <p className="success-text">Сохранено</p>}
      {testResult && <pre style={{ whiteSpace: "pre-wrap", fontSize: "0.85rem" }}>{testResult}</pre>}
      {testError && <p className="error-text">{testError}</p>}
    </div>
  );
}

function HhSettingsCard() {
  const qc = useQueryClient();
  const { data: status } = useQuery({ queryKey: ["hh-status"], queryFn: hhGetStatus });
  const [clientId, setClientId] = useState("");
  const [clientSecret, setClientSecret] = useState("");
  const [error, setError] = useState<string | null>(null);

  const saveCreds = useMutation({
    mutationFn: () => hhSaveClientCredentials(clientId, clientSecret),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["hh-status"] }),
  });

  const connect = useMutation({
    mutationFn: () => hhConnect(),
    onSuccess: () => {
      setError(null);
      qc.invalidateQueries({ queryKey: ["hh-status"] });
    },
    onError: (e) => setError(String(e)),
  });

  const disconnect = useMutation({
    mutationFn: () => hhDisconnect(),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["hh-status"] }),
  });

  return (
    <div className="card">
      <h2>
        hh.ru{" "}
        {status?.connected ? (
          <span className="status-pill status-pill--ok">подключён{status.name ? `: ${status.name}` : ""}</span>
        ) : (
          <span className="status-pill status-pill--off">не подключён</span>
        )}
      </h2>
      <p className="muted">
        1. Зарегистрируйте приложение на{" "}
        <a href="https://dev.hh.ru/admin" target="_blank" rel="noreferrer">
          dev.hh.ru/admin
        </a>
        . 2. В качестве Redirect URI укажите ровно{" "}
        <code>http://localhost:47812/callback</code>. 3. Вставьте Client ID и Client Secret ниже.
      </p>
      <div className="field-row">
        <div className="field">
          <label>Client ID</label>
          <input type="text" value={clientId} onChange={(e) => setClientId(e.target.value)} />
        </div>
        <div className="field">
          <label>Client Secret</label>
          <input type="password" value={clientSecret} onChange={(e) => setClientSecret(e.target.value)} />
        </div>
      </div>
      <div className="field-row">
        <button onClick={() => saveCreds.mutate()} disabled={saveCreds.isPending || !clientId || !clientSecret}>
          Сохранить credentials
        </button>
        <button className="secondary" onClick={() => connect.mutate()} disabled={connect.isPending}>
          {connect.isPending ? "Открываю браузер..." : "Подключить hh.ru"}
        </button>
        {status?.connected && (
          <button className="danger" onClick={() => disconnect.mutate()}>
            Отключить
          </button>
        )}
      </div>
      {error && <p className="error-text">{error}</p>}
    </div>
  );
}

function HabrSettingsCard() {
  const { data: loggedIn, refetch } = useQuery({ queryKey: ["habr-status"], queryFn: habrGetStatus });

  const openLogin = useMutation({
    mutationFn: () => habrOpenLogin(),
  });

  return (
    <div className="card">
      <h2>
        Habr Career{" "}
        {loggedIn ? (
          <span className="status-pill status-pill--ok">вы вошли</span>
        ) : (
          <span className="status-pill status-pill--off">не авторизован</span>
        )}
      </h2>
      <p className="muted">
        У Habr Career нет публичного API для откликов, поэтому приложение открывает встроенное окно с настоящим
        сайтом — вы логинитесь сами, приложение не видит пароль. Автоматизация откликов на Habr работает через
        скрипты на странице и может сломаться, если Habr изменит вёрстку — такие случаи помечаются как «требует
        проверки».
      </p>
      <div className="field-row">
        <button onClick={() => openLogin.mutate()} disabled={openLogin.isPending}>
          Открыть окно входа
        </button>
        <button className="secondary" onClick={() => refetch()}>
          Проверить статус
        </button>
      </div>
    </div>
  );
}

function SearchPrefsCard() {
  const qc = useQueryClient();
  const { data } = useQuery({ queryKey: ["search-prefs"], queryFn: getSearchPrefs });
  const [form, setForm] = useState<SearchPrefs | null>(null);
  const current = form ?? data ?? null;

  const save = useMutation({
    mutationFn: (prefs: SearchPrefs) => saveSearchPrefs(prefs),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["search-prefs"] }),
  });

  if (!current) return <div className="card">Загрузка...</div>;

  const update = (patch: Partial<SearchPrefs>) => setForm({ ...current, ...patch });

  return (
    <div className="card">
      <h2>Параметры поиска и автопилота</h2>

      <div className="field">
        <label>Ключевые слова (что искать)</label>
        <input type="text" value={current.keywords} onChange={(e) => update({ keywords: e.target.value })} />
      </div>
      <div className="field">
        <label>Стоп-слова через запятую (пропускать вакансии с этими словами)</label>
        <input
          type="text"
          value={current.exclude_keywords}
          onChange={(e) => update({ exclude_keywords: e.target.value })}
        />
      </div>

      <div className="checkbox-row">
        <input type="checkbox" checked={current.hh_enabled} onChange={(e) => update({ hh_enabled: e.target.checked })} />
        <label>Искать и откликаться на hh.ru</label>
      </div>
      <div className="checkbox-row">
        <input
          type="checkbox"
          checked={current.habr_enabled}
          onChange={(e) => update({ habr_enabled: e.target.checked })}
        />
        <label>Искать и откликаться на Habr Career</label>
      </div>

      <div className="field-row">
        <div className="field">
          <label>Мин. AI match score для отклика (0-100)</label>
          <input
            type="number"
            min={0}
            max={100}
            value={current.match_threshold}
            onChange={(e) => update({ match_threshold: Number(e.target.value) })}
          />
        </div>
        <div className="field">
          <label>Макс. откликов в сутки</label>
          <input
            type="number"
            min={1}
            value={current.max_applications_per_day}
            onChange={(e) => update({ max_applications_per_day: Number(e.target.value) })}
          />
        </div>
        <div className="field">
          <label>Интервал проверки (минуты)</label>
          <input
            type="number"
            min={5}
            value={current.poll_interval_minutes}
            onChange={(e) => update({ poll_interval_minutes: Number(e.target.value) })}
          />
        </div>
      </div>

      <button onClick={() => save.mutate(current)} disabled={save.isPending}>
        Сохранить
      </button>
      {save.isSuccess && <p className="success-text">Сохранено</p>}
    </div>
  );
}
