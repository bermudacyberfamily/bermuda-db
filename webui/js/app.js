// Bermuda DB Management Console - Main Application

class BermudaDBApp {
    constructor() {
        this.currentPage = 'dashboard';
        this.isConnected = false;
        this.websocket = null;
        this.charts = new Map();
        this.refreshInterval = null;
        this.stats = {
            serverStatus: 'online',
            collections: 0,
            documents: 0,
            storage: 0,
            connections: 0,
            queries: 0
        };
        
        this.init();
    }
    
    async init() {
        try {
            // Show loading screen
            this.showLoading('Initializing Bermuda DB Management Console...');
            
            // Initialize components
            await this.initializeAPI();
            await this.setupEventListeners();
            await this.connectWebSocket();
            await this.loadInitialData();
            
            // Hide loading screen
            this.hideLoading();
            
            // Start periodic updates
            this.startPeriodicUpdates();
            
            console.log('Bermuda DB Management Console initialized successfully');
        } catch (error) {
            console.error('Failed to initialize application:', error);
            this.showError('Failed to initialize application', error.message);
            this.hideLoading();
        }
    }
    
    showLoading(message = 'Loading...') {
        const loadingScreen = document.getElementById('loading-screen');
        const loadingText = document.querySelector('.loading-text');
        if (loadingText) loadingText.textContent = message;
        loadingScreen.style.display = 'flex';
        document.getElementById('app').style.display = 'none';
    }
    
    hideLoading() {
        document.getElementById('loading-screen').style.display = 'none';
        document.getElementById('app').style.display = 'flex';
    }
    
    async initializeAPI() {
        // Test API connection
        try {
            const response = await fetch(`${CONFIG.API_BASE_URL}/health`, {
                method: 'GET',
                timeout: CONFIG.API_TIMEOUT
            });
            
            if (response.ok) {
                this.isConnected = true;
                this.updateConnectionStatus('online');
            } else {
                throw new Error(`HTTP ${response.status}`);
            }
        } catch (error) {
            this.isConnected = false;
            this.updateConnectionStatus('offline');
            throw new Error(`Cannot connect to Bermuda DB API: ${error.message}`);
        }
    }
    
    setupEventListeners() {
        // Navigation
        document.querySelectorAll('.nav-item').forEach(item => {
            item.addEventListener('click', (e) => {
                e.preventDefault();
                const page = e.currentTarget.dataset.page;
                if (page) this.navigateTo(page);
            });
        });
        
        // Sidebar toggle (mobile)
        const sidebarToggle = document.getElementById('sidebar-toggle');
        if (sidebarToggle) {
            sidebarToggle.addEventListener('click', () => {
                document.querySelector('.sidebar').classList.toggle('open');
            });
        }
        
        // Global search
        const globalSearch = document.getElementById('global-search');
        if (globalSearch) {
            globalSearch.addEventListener('input', debounce((e) => {
                this.performGlobalSearch(e.target.value);
            }, 300));
        }
        
        // Header actions
        document.getElementById('refresh-btn')?.addEventListener('click', () => {
            this.refreshCurrentPage();
        });
        
        document.getElementById('fullscreen-btn')?.addEventListener('click', () => {
            this.toggleFullscreen();
        });
        
        // Quick actions
        document.getElementById('create-collection-btn')?.addEventListener('click', () => {
            this.showCreateCollectionModal();
        });
        
        document.getElementById('run-query-btn')?.addEventListener('click', () => {
            this.navigateTo('query');
        });
        
        document.getElementById('backup-btn')?.addEventListener('click', () => {
            this.initiateBackup();
        });
        
        document.getElementById('optimize-btn')?.addEventListener('click', () => {
            this.optimizeDatabase();
        });
        
        // Chart time range
        document.getElementById('chart-timerange')?.addEventListener('change', (e) => {
            this.updateChartTimeRange(e.target.value);
        });
        
        // Window events
        window.addEventListener('beforeunload', () => {
            this.cleanup();
        });
        
        // Responsive handling
        this.handleResponsiveLayout();
        window.addEventListener('resize', () => {
            this.handleResponsiveLayout();
        });
    }
    
    async connectWebSocket() {
        try {
            this.websocket = new WebSocket(CONFIG.WEBSOCKET_URL);
            
            this.websocket.onopen = () => {
                console.log('WebSocket connected');
                this.updateConnectionStatus('online');
            };
            
            this.websocket.onmessage = (event) => {
                try {
                    const data = JSON.parse(event.data);
                    this.handleWebSocketMessage(data);
                } catch (error) {
                    console.error('Failed to parse WebSocket message:', error);
                }
            };
            
            this.websocket.onclose = () => {
                console.log('WebSocket disconnected');
                this.updateConnectionStatus('offline');
                // Attempt reconnection after delay
                setTimeout(() => {
                    if (this.isConnected) this.connectWebSocket();
                }, CONFIG.WEBSOCKET_RECONNECT_INTERVAL);
            };
            
            this.websocket.onerror = (error) => {
                console.error('WebSocket error:', error);
                this.updateConnectionStatus('error');
            };
            
        } catch (error) {
            console.error('Failed to connect WebSocket:', error);
            this.updateConnectionStatus('offline');
        }
    }
    
    handleWebSocketMessage(data) {
        switch (data.type) {
            case 'stats_update':
                this.updateStats(data.payload);
                break;
            case 'collection_created':
                this.addActivity('Collection created', data.payload.name);
                this.updateCollectionCount();
                break;
            case 'query_executed':
                this.addActivity('Query executed', data.payload.collection);
                break;
            case 'alert':
                this.showAlert(data.payload);
                break;
            default:
                console.log('Unknown WebSocket message type:', data.type);
        }
    }
    
    async loadInitialData() {
        try {
            // Load server stats
            await this.loadServerStats();
            
            // Load collections
            await this.loadCollections();
            
            // Initialize dashboard
            this.initializeDashboard();
            
        } catch (error) {
            console.error('Failed to load initial data:', error);
            throw error;
        }
    }
    
    async loadServerStats() {
        try {
            const response = await fetch(`${CONFIG.API_BASE_URL}/api/stats`);
            if (response.ok) {
                const stats = await response.json();
                this.updateStats(stats);
            }
        } catch (error) {
            console.error('Failed to load server stats:', error);
        }
    }
    
    async loadCollections() {
        try {
            const response = await fetch(`${CONFIG.API_BASE_URL}/api/collections`);
            if (response.ok) {
                const collections = await response.json();
                this.updateCollectionsDisplay(collections);
            }
        } catch (error) {
            console.error('Failed to load collections:', error);
        }
    }
    
    updateStats(stats) {
        this.stats = { ...this.stats, ...stats };
        
        // Update stat cards
        document.getElementById('server-status-value').textContent = 
            this.stats.serverStatus === 'online' ? 'Online' : 'Offline';
        document.getElementById('collections-stat').textContent = this.stats.collections;
        document.getElementById('documents-stat').textContent = this.formatNumber(this.stats.documents);
        document.getElementById('storage-stat').textContent = this.formatBytes(this.stats.storage);
        document.getElementById('connections-stat').textContent = this.stats.connections;
        document.getElementById('queries-stat').textContent = this.stats.queries;
        
        // Update navigation badges
        document.getElementById('collections-count').textContent = this.stats.collections;
        
        // Update health metrics
        this.updateHealthMetrics(stats);
        
        // Update charts if visible
        if (this.currentPage === 'dashboard') {
            this.updatePerformanceChart(stats);
        }
    }
    
    updateHealthMetrics(stats) {
        if (stats.memoryUsage !== undefined) {
            const memoryPercent = Math.round(stats.memoryUsage * 100);
            document.getElementById('memory-progress').style.width = `${memoryPercent}%`;
            document.getElementById('memory-value').textContent = `${memoryPercent}%`;
            
            const memoryBar = document.getElementById('memory-progress');
            memoryBar.className = 'metric-progress';
            if (memoryPercent > CONFIG.MONITORING.ALERT_THRESHOLDS.MEMORY_CRITICAL) {
                memoryBar.classList.add('error');
            } else if (memoryPercent > CONFIG.MONITORING.ALERT_THRESHOLDS.MEMORY_WARNING) {
                memoryBar.classList.add('warning');
            }
        }
        
        if (stats.cpuUsage !== undefined) {
            const cpuPercent = Math.round(stats.cpuUsage * 100);
            document.getElementById('cpu-progress').style.width = `${cpuPercent}%`;
            document.getElementById('cpu-value').textContent = `${cpuPercent}%`;
            
            const cpuBar = document.getElementById('cpu-progress');
            cpuBar.className = 'metric-progress';
            if (cpuPercent > CONFIG.MONITORING.ALERT_THRESHOLDS.CPU_CRITICAL) {
                cpuBar.classList.add('error');
            } else if (cpuPercent > CONFIG.MONITORING.ALERT_THRESHOLDS.CPU_WARNING) {
                cpuBar.classList.add('warning');
            }
        }
        
        if (stats.diskUsage !== undefined) {
            const diskPercent = Math.round(stats.diskUsage * 100);
            document.getElementById('disk-progress').style.width = `${diskPercent}%`;
            document.getElementById('disk-value').textContent = `${diskPercent}%`;
            
            const diskBar = document.getElementById('disk-progress');
            diskBar.className = 'metric-progress';
            if (diskPercent > CONFIG.MONITORING.ALERT_THRESHOLDS.DISK_CRITICAL) {
                diskBar.classList.add('error');
            } else if (diskPercent > CONFIG.MONITORING.ALERT_THRESHOLDS.DISK_WARNING) {
                diskBar.classList.add('warning');
            }
        }
    }
    
    navigateTo(page) {
        // Update active nav item
        document.querySelectorAll('.nav-item').forEach(item => {
            item.classList.remove('active');
        });
        document.querySelector(`[data-page="${page}"]`)?.classList.add('active');
        
        // Update breadcrumb
        document.getElementById('current-page').textContent = 
            page.charAt(0).toUpperCase() + page.slice(1);
        
        // Show/hide pages
        document.querySelectorAll('.page').forEach(pageEl => {
            pageEl.classList.remove('active');
        });
        document.getElementById(`${page}-page`)?.classList.add('active');
        
        this.currentPage = page;
        
        // Load page-specific data
        this.loadPageData(page);
    }
    
    async loadPageData(page) {
        switch (page) {
            case 'collections':
                await this.loadCollections();
                break;
            case 'monitoring':
                await this.loadMonitoringData();
                break;
            case 'query':
                this.initializeQueryEditor();
                break;
            // Add other pages as needed
        }
    }
    
    initializeDashboard() {
        this.initializePerformanceChart();
        this.loadRecentActivity();
    }
    
    initializePerformanceChart() {
        const ctx = document.getElementById('performance-chart');
        if (!ctx) return;
        
        this.performanceChart = new Chart(ctx, {
            type: 'line',
            data: {
                labels: [],
                datasets: [{
                    label: 'Queries/sec',
                    data: [],
                    borderColor: CONFIG.CHART_COLORS.PRIMARY,
                    backgroundColor: CONFIG.CHART_COLORS.PRIMARY + '20',
                    tension: 0.4
                }, {
                    label: 'Connections',
                    data: [],
                    borderColor: CONFIG.CHART_COLORS.SUCCESS,
                    backgroundColor: CONFIG.CHART_COLORS.SUCCESS + '20',
                    tension: 0.4
                }]
            },
            options: {
                responsive: true,
                maintainAspectRatio: false,
                plugins: {
                    legend: {
                        position: 'bottom'
                    }
                },
                scales: {
                    y: {
                        beginAtZero: true
                    },
                    x: {
                        type: 'time',
                        time: {
                            displayFormats: {
                                minute: 'HH:mm'
                            }
                        }
                    }
                }
            }
        });
        
        this.charts.set('performance', this.performanceChart);
    }
    
    updatePerformanceChart(stats) {
        const chart = this.charts.get('performance');
        if (!chart) return;
        
        const now = new Date();
        const data = chart.data;
        
        // Add new data point
        data.labels.push(now);
        data.datasets[0].data.push(stats.queries || 0);
        data.datasets[1].data.push(stats.connections || 0);
        
        // Keep only last 20 points
        if (data.labels.length > 20) {
            data.labels.shift();
            data.datasets.forEach(dataset => dataset.data.shift());
        }
        
        chart.update('none');
    }
    
    addActivity(title, details = '') {
        const feed = document.getElementById('activity-feed');
        if (!feed) return;
        
        const activityItem = document.createElement('div');
        activityItem.className = 'activity-item';
        activityItem.innerHTML = `
            <div class="activity-icon">
                <i class="fas fa-info-circle"></i>
            </div>
            <div class="activity-content">
                <div class="activity-title">${title} ${details}</div>
                <div class="activity-time">Just now</div>
            </div>
        `;
        
        feed.insertBefore(activityItem, feed.firstChild);
        
        // Keep only last 10 activities
        while (feed.children.length > 10) {
            feed.removeChild(feed.lastChild);
        }
    }
    
    updateConnectionStatus(status) {
        const indicator = document.getElementById('status-indicator');
        const label = document.getElementById('status-label');
        
        if (indicator && label) {
            indicator.className = `status-indicator ${status === 'online' ? 'online' : 'offline'}`;
            label.textContent = status === 'online' ? 'Connected' : 'Disconnected';
        }
    }
    
    startPeriodicUpdates() {
        this.refreshInterval = setInterval(async () => {
            if (this.isConnected) {
                await this.loadServerStats();
            }
        }, CONFIG.REFRESH_INTERVAL);
    }
    
    showToast(message, type = 'info', duration = CONFIG.TOAST_DURATION) {
        const container = document.getElementById('toast-container');
        if (!container) return;
        
        const toast = document.createElement('div');
        toast.className = `toast ${type}`;
        toast.innerHTML = `
            <div class="toast-content">
                <i class="fas fa-${type === 'success' ? 'check-circle' : type === 'error' ? 'exclamation-circle' : 'info-circle'}"></i>
                <span>${message}</span>
            </div>
            <button class="toast-close">&times;</button>
        `;
        
        container.appendChild(toast);
        
        // Auto remove
        setTimeout(() => {
            toast.remove();
        }, duration);
        
        // Manual close
        toast.querySelector('.toast-close')?.addEventListener('click', () => {
            toast.remove();
        });
    }
    
    showError(title, message) {
        this.showToast(`${title}: ${message}`, 'error');
    }
    
    formatNumber(num) {
        if (num >= 1e9) return (num / 1e9).toFixed(1) + 'B';
        if (num >= 1e6) return (num / 1e6).toFixed(1) + 'M';
        if (num >= 1e3) return (num / 1e3).toFixed(1) + 'K';
        return num.toString();
    }
    
    formatBytes(bytes) {
        if (bytes === 0) return '0 B';
        const k = 1024;
        const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
        const i = Math.floor(Math.log(bytes) / Math.log(k));
        return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
    }
    
    handleResponsiveLayout() {
        // Handle responsive layout changes
        const isMobile = window.innerWidth <= 768;
        document.body.classList.toggle('mobile', isMobile);
    }
    
    cleanup() {
        // Clean up resources
        if (this.refreshInterval) {
            clearInterval(this.refreshInterval);
        }
        
        if (this.websocket) {
            this.websocket.close();
        }
        
        this.charts.forEach(chart => {
            chart.destroy();
        });
    }
}

// Utility functions
function debounce(func, wait) {
    let timeout;
    return function executedFunction(...args) {
        const later = () => {
            clearTimeout(timeout);
            func(...args);
        };
        clearTimeout(timeout);
        timeout = setTimeout(later, wait);
    };
}

// Initialize app when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
    window.app = new BermudaDBApp();
});