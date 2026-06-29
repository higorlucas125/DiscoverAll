import { Navigate, type RouteObject } from 'react-router-dom';
import { Shell } from './components/layout/Shell';
import { ProtectedRoute } from './components/layout/ProtectedRoute';
import {
  LazyLoginPage,
  LazyDashboardPage,
  LazyUsersPage,
  LazyProfilePage,
  LazyBucketsPage,
  LazyBucketDetailPage,
  LazyInstancesPage,
  LazyClustersPage,
  LazyApiGatewayPage,
  LazyLoadBalancersPage,
  LazyCloudWatchPage,
  SuspenseWrapper,
} from './routes.lazy';

export const routes: RouteObject[] = [
  {
    path: '/login',
    element: (
      <SuspenseWrapper>
        <LazyLoginPage />
      </SuspenseWrapper>
    ),
  },
  {
    path: '/',
    element: <ProtectedRoute />,
    children: [
      {
        element: <Shell />,
        children: [
          {
            index: true,
            element: <Navigate to="/dashboard" replace />,
          },
          {
            path: 'dashboard',
            element: (
              <SuspenseWrapper>
                <LazyDashboardPage />
              </SuspenseWrapper>
            ),
          },
          {
            path: 'iam/users',
            element: (
              <SuspenseWrapper>
                <LazyUsersPage />
              </SuspenseWrapper>
            ),
          },
          {
            path: 'iam/profile',
            element: (
              <SuspenseWrapper>
                <LazyProfilePage />
              </SuspenseWrapper>
            ),
          },
          {
            path: 's3/buckets',
            element: (
              <SuspenseWrapper>
                <LazyBucketsPage />
              </SuspenseWrapper>
            ),
          },
          {
            path: 's3/buckets/:name',
            element: (
              <SuspenseWrapper>
                <LazyBucketDetailPage />
              </SuspenseWrapper>
            ),
          },
          {
            path: 'ec2',
            element: (
              <SuspenseWrapper>
                <LazyInstancesPage />
              </SuspenseWrapper>
            ),
          },
          {
            path: 'ecs',
            element: (
              <SuspenseWrapper>
                <LazyClustersPage />
              </SuspenseWrapper>
            ),
          },
          {
            path: 'api-gateway',
            element: (
              <SuspenseWrapper>
                <LazyApiGatewayPage />
              </SuspenseWrapper>
            ),
          },
          {
            path: 'elb',
            element: (
              <SuspenseWrapper>
                <LazyLoadBalancersPage />
              </SuspenseWrapper>
            ),
          },
          {
            path: 'cloudwatch',
            element: (
              <SuspenseWrapper>
                <LazyCloudWatchPage />
              </SuspenseWrapper>
            ),
          },
          {
            path: '*',
            element: <Navigate to="/dashboard" replace />,
          },
        ],
      },
    ],
  },
];
