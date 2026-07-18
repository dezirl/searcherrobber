import { NavLink, Route, Routes } from "react-router-dom";
import DashboardPage from "./pages/DashboardPage";
import SettingsPage from "./pages/SettingsPage";
import ResumePage from "./pages/ResumePage";
import JobsPage from "./pages/JobsPage";
import ApplicationsPage from "./pages/ApplicationsPage";

const NAV_ITEMS = [
  { to: "/", label: "Дашборд", end: true },
  { to: "/jobs", label: "Вакансии" },
  { to: "/applications", label: "Отклики" },
  { to: "/resume", label: "Резюме" },
  { to: "/settings", label: "Настройки" },
];

function App() {
  return (
    <div className="app-shell">
      <nav className="sidebar">
        <div className="sidebar-title">Job Autopilot</div>
        {NAV_ITEMS.map((item) => (
          <NavLink
            key={item.to}
            to={item.to}
            end={item.end}
            className={({ isActive }) => "nav-link" + (isActive ? " nav-link--active" : "")}
          >
            {item.label}
          </NavLink>
        ))}
      </nav>
      <main className="content">
        <Routes>
          <Route path="/" element={<DashboardPage />} />
          <Route path="/jobs" element={<JobsPage />} />
          <Route path="/applications" element={<ApplicationsPage />} />
          <Route path="/resume" element={<ResumePage />} />
          <Route path="/settings" element={<SettingsPage />} />
        </Routes>
      </main>
    </div>
  );
}

export default App;
