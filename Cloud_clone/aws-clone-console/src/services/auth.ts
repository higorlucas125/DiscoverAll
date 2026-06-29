import api from './api';
import type { LoginRequest, RegisterRequest, TokenResponse, UserResponse } from '../types/auth';

export const authService = {
  login: async (data: LoginRequest): Promise<TokenResponse> => {
    const response = await api.post<TokenResponse>('/iam/auth/login', data);
    return response.data;
  },

  register: async (data: RegisterRequest): Promise<TokenResponse> => {
    const response = await api.post<TokenResponse>('/iam/auth/register', data);
    return response.data;
  },

  me: async (): Promise<UserResponse> => {
    const response = await api.get<UserResponse>('/iam/auth/me');
    return response.data;
  },

  listUsers: async (): Promise<UserResponse[]> => {
    const response = await api.get<UserResponse[]>('/iam/users');
    return response.data;
  },
};
