import { Card } from '../../components/ui/Card';

export function ClustersPage() {
  return (
    <div>
      <h1 className="text-2xl font-bold text-gray-900 mb-6">ECS Clusters</h1>
      <Card>
        <div className="flex flex-col items-center justify-center py-12">
          <span className="text-5xl mb-4">🐳</span>
          <h2 className="text-lg font-semibold text-gray-700 mb-2">Coming Soon</h2>
          <p className="text-gray-500 text-center max-w-md">
            ECS container orchestration is under development. Check back soon to manage clusters and services.
          </p>
        </div>
      </Card>
    </div>
  );
}
