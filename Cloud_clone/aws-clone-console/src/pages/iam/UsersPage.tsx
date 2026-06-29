import { useQuery } from '@tanstack/react-query';
import { authService } from '../../services/auth';
import { Card } from '../../components/ui/Card';
import { Table } from '../../components/ui/Table';
import { Loading } from '../../components/common/Loading';
import { ErrorState } from '../../components/common/ErrorState';
import { EmptyState } from '../../components/common/EmptyState';
import { formatDate } from '../../utils/formatters';
import { useAuthStore } from '../../stores/authStore';

export function UsersPage() {
  const { user: currentUser } = useAuthStore();
  const isAdmin = currentUser?.role === 'admin';

  const {
    data: users,
    isLoading,
    isError,
    error,
    refetch,
  } = useQuery({
    queryKey: ['users'],
    queryFn: authService.listUsers,
    enabled: isAdmin,
  });

  if (!isAdmin) {
    return (
      <div>
        <h1 className="text-2xl font-bold text-gray-900 mb-6">Users</h1>
        <Card>
          <p className="text-gray-500">
            You do not have admin privileges to view this page.
          </p>
        </Card>
      </div>
    );
  }

  if (isLoading) {
    return (
      <div>
        <h1 className="text-2xl font-bold text-gray-900 mb-6">Users</h1>
        <Loading fullPage message="Loading users..." />
      </div>
    );
  }

  if (isError) {
    return (
      <div>
        <h1 className="text-2xl font-bold text-gray-900 mb-6">Users</h1>
        <ErrorState
          message={error instanceof Error ? error.message : 'Failed to load users'}
          onRetry={() => refetch()}
        />
      </div>
    );
  }

  if (!users || users.length === 0) {
    return (
      <div>
        <h1 className="text-2xl font-bold text-gray-900 mb-6">Users</h1>
        <Card>
          <EmptyState message="No users found" />
        </Card>
      </div>
    );
  }

  const headers = ['Name', 'Email', 'Role', 'Created At'];
  const rows = users.map((u) => [
    <span key={`name-${u.id}`} className="font-medium">{u.name}</span>,
    u.email,
    <span key={`role-${u.id}`} className={`px-2 py-0.5 rounded-full text-xs font-medium ${
      u.role === 'admin' ? 'bg-purple-100 text-purple-800' : 'bg-blue-100 text-blue-800'
    }`}>
      {u.role}
    </span>,
    u.created_at ? formatDate(u.created_at) : '-',
  ]);

  return (
    <div>
      <div className="mb-6">
        <h1 className="text-2xl font-bold text-gray-900">Users</h1>
        <p className="text-gray-500 mt-1">Manage IAM users</p>
      </div>

      <Card>
        <Table headers={headers} rows={rows} />
      </Card>
    </div>
  );
}
