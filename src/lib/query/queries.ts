import { queryOptions } from "@tanstack/react-query";
import * as tasksApi from "@/lib/api/tasks";
import * as stepsApi from "@/lib/api/steps";
import * as policiesApi from "@/lib/api/policies";
import * as providersApi from "@/lib/api/providers";
import * as projectsApi from "@/lib/api/projects";

export const taskQueries = {
  list: (projectId: string) =>
    queryOptions({
      queryKey: ["tasks", projectId] as const,
      queryFn: () => tasksApi.listTasks(projectId),
    }),
  detail: (taskId: string) =>
    queryOptions({
      queryKey: ["tasks", "detail", taskId] as const,
      queryFn: () => tasksApi.getTask(taskId),
    }),
};

export const stepQueries = {
  list: (taskId: string) =>
    queryOptions({
      queryKey: ["steps", taskId] as const,
      queryFn: () => stepsApi.listSteps(taskId),
    }),
  detail: (stepId: string) =>
    queryOptions({
      queryKey: ["steps", "detail", stepId] as const,
      queryFn: () => stepsApi.getStep(stepId),
    }),
};

export const policyQueries = {
  list: () =>
    queryOptions({
      queryKey: ["policies"] as const,
      queryFn: () => policiesApi.listPolicies(),
    }),
  detail: (policyId: string) =>
    queryOptions({
      queryKey: ["policies", policyId] as const,
      queryFn: () => policiesApi.getPolicy(policyId),
    }),
};

export const providerQueries = {
  list: () =>
    queryOptions({
      queryKey: ["providers"] as const,
      queryFn: () => providersApi.listProviders(),
    }),
  detail: (providerId: string) =>
    queryOptions({
      queryKey: ["providers", providerId] as const,
      queryFn: () => providersApi.getProviderStatus(providerId),
    }),
};

export const projectQueries = {
  recent: () =>
    queryOptions({
      queryKey: ["projects", "recent"] as const,
      queryFn: () => projectsApi.listRecentProjects(),
    }),
};
