import { apiClient, Mapping } from './client';

export const mappingsApi = {
  list: async (): Promise<Mapping[]> => {
    const { data } = await apiClient.get('/mappings');
    return data;
  },

  get: async (id: string): Promise<Mapping> => {
    const { data } = await apiClient.get(`/mappings/${id}`);
    return data;
  },

  create: async (connectionId: string): Promise<Mapping> => {
    const { data } = await apiClient.post('/mappings', { connection_id: connectionId });
    return data;
  },

  generateOutput: async (mappingId: string, formats: string[]): Promise<Record<string, string>> => {
    const { data } = await apiClient.post(`/outputs/${mappingId}`, { formats });
    return data;
  },
};