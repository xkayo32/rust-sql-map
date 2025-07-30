import { apiClient, Connection, CreateConnectionRequest, TestConnectionResponse } from './client';

export const connectionsApi = {
  list: async (): Promise<Connection[]> => {
    const { data } = await apiClient.get('/connections');
    return data;
  },

  create: async (request: CreateConnectionRequest): Promise<Connection> => {
    const { data } = await apiClient.post('/connections', request);
    return data;
  },

  delete: async (id: string): Promise<void> => {
    await apiClient.delete(`/connections/${id}`);
  },

  test: async (id: string): Promise<TestConnectionResponse> => {
    const { data } = await apiClient.post(`/connections/${id}/test`);
    return data;
  },
};