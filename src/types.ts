export interface ServiceInstance {
  id: string;
  catalogId: string;
  name: string;
  url: string;
  iconColor: string;
  iconLabel: string;
}

export interface AppStateSnapshot {
  services: ServiceInstance[];
  activeServiceId: string | null;
  sidebarWidth: number;
}

export interface CatalogService {
  id: string;
  name: string;
  url: string;
  category: "Messaging" | "Work" | "AI";
  color: string;
  short: string;
  featured?: boolean;
}
