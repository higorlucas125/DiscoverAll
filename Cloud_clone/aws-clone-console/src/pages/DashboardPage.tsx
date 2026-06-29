import { Link } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { useAuthStore } from '../stores/authStore';
import { s3Service } from '../services/s3';
import { authService } from '../services/auth';
import { Card } from '../components/ui/Card';
import { ErrorState } from '../components/common/ErrorState';
import { NAV_ITEMS } from '../utils/constants';

export function DashboardPage() {
  const { user } = useAuthStore();

  const {
    data: buckets,
    isLoading: bucketsLoading,
    isError: bucketsError,
    refetch: refetchBuckets,
  } = useQuery({
    queryKey: ['buckets'],
    queryFn: s3Service.listBuckets,
  });

  const {
    data: users,
    isLoading: usersLoading,
    isError: usersError,
    refetch: refetchUsers,
  } = useQuery({
    queryKey: ['users'],
    queryFn: authService.listUsers,
  });

  const activeServices = NAV_ITEMS.length;

  const summaryCards = [
    {
      title: 'Active Services',
      value: activeServices,
      color: 'bg-blue-500',
      isLoading: false,
      isError: false,
    },
    {
      title: 'Buckets',
      value: buckets?.length ?? 0,
      color: 'bg-green-500',
      isLoading: bucketsLoading,
      isError: bucketsError,
    },
    {
      title: 'Users',
      value: users?.length ?? 0,
      color: 'bg-purple-500',
      isLoading: usersLoading,
      isError: usersError,
    },
  ];

  return (
    <div>
      <div className="mb-6">
        <h1 className="text-2xl font-bold text-gray-900">Dashboard</h1>
        <p className="text-gray-500 mt-1">Welcome back, {user?.name || 'User'}</p>
      </div>

      {/* Summary Cards */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-8">
        {summaryCards.map((card) => (
          <Card key={card.title}>
            <div className="flex items-center gap-4">
              <div className={`w-12 h-12 rounded-lg ${card.color} flex items-center justify-center`}>
                <span className="text-white text-xl font-bold">
                  {card.isLoading ? (
                    <svg className="animate-spin h-5 w-5" viewBox="0 0 24 24" fill="none">
                      <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" />
                      <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z" />
                    </svg>
                  ) : card.isError ? (
                    '!'
                  ) : (
                    card.value
                  )}
                </span>
              </div>
              <div>
                <p className="text-sm text-gray-500">{card.title}</p>
                <p className="text-2xl font-bold text-gray-900">
                  {card.isLoading ? '...' : card.isError ? 'Error' : card.value}
                </p>
              </div>
            </div>
          </Card>
        ))}
      </div>

      {/* User Info */}
      {user && (
        <Card className="mb-8" title="Your Profile">
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <p className="text-sm text-gray-500">Name</p>
              <p className="text-sm font-medium text-gray-900">{user.name}</p>
            </div>
            <div>
              <p className="text-sm text-gray-500">Email</p>
              <p className="text-sm font-medium text-gray-900">{user.email}</p>
            </div>
            <div>
              <p className="text-sm text-gray-500">Role</p>
              <p className="text-sm font-medium text-gray-900">{user.role}</p>
            </div>
            <div>
              <p className="text-sm text-gray-500">ID</p>
              <p className="text-sm font-medium text-gray-900 font-mono text-xs">{user.id}</p>
            </div>
          </div>
        </Card>
      )}

      {/* Errors */}
      {bucketsError && (
        <ErrorState message="Failed to load buckets" onRetry={() => refetchBuckets()} />
      )}
      {usersError && (
        <ErrorState message="Failed to load users" onRetry={() => refetchUsers()} />
      )}

      {/* Quick Links */}
      <Card title="Quick Access">
        <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
          {NAV_ITEMS.map((item) => (
            <Link
              key={item.path}
              to={item.path}
              className="flex items-center gap-2 p-3 rounded-md bg-gray-50 hover:bg-gray-100 transition-colors border border-gray-200"
            >
              <span className="text-lg">{item.icon}</span>
              <span className="text-sm font-medium text-gray-700">{item.label}</span>
            </Link>
          ))}
        </div>
      </Card>
    </div>
  );
}
