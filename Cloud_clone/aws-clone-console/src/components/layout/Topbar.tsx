import { useAuthStore } from '../../stores/authStore';
import { useNavigate } from 'react-router-dom';
import { Button } from '../ui/Button';

interface TopbarProps {
  onMenuToggle: () => void;
}

export function Topbar({ onMenuToggle }: TopbarProps) {
  const { user, logout } = useAuthStore();
  const navigate = useNavigate();

  const handleLogout = () => {
    logout();
    navigate('/login');
  };

  return (
    <header className="bg-gray-800 text-white h-14 flex items-center px-4 shadow-md sticky top-0 z-10">
      {/* Mobile menu toggle */}
      <button
        className="lg:hidden mr-3 p-1 rounded hover:bg-gray-700 transition-colors"
        onClick={onMenuToggle}
        aria-label="Toggle menu"
      >
        <svg className="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6h16M4 12h16M4 18h16" />
        </svg>
      </button>

      {/* Logo */}
      <div className="flex items-center gap-2">
        <span className="font-bold text-orange-400 text-lg">AWS</span>
        <span className="text-gray-300 text-sm hidden sm:inline">Clone</span>
      </div>

      {/* Spacer */}
      <div className="flex-1" />

      {/* User info & logout */}
      <div className="flex items-center gap-4">
        <div className="flex items-center gap-2">
          <div className="w-8 h-8 rounded-full bg-orange-500 flex items-center justify-center text-sm font-bold">
            {user?.name?.charAt(0)?.toUpperCase() || 'U'}
          </div>
          <span className="text-sm text-gray-300 hidden sm:inline">{user?.name || 'User'}</span>
        </div>
        <Button variant="ghost" onClick={handleLogout} className="text-gray-300 hover:text-white text-sm">
          Sign Out
        </Button>
      </div>
    </header>
  );
}
