#!/bin/bash

# Bermuda DB Kubernetes Deployment Script
# Deploys Bermuda DB to Kubernetes cluster

set -e

NAMESPACE=${1:-"bermuda-db"}
ENVIRONMENT=${2:-"production"}
DRY_RUN=${3:-"false"}

echo "Deploying Bermuda DB to Kubernetes"
echo "Namespace: $NAMESPACE"
echo "Environment: $ENVIRONMENT"
echo "Dry Run: $DRY_RUN"

# Script directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Check if kubectl is available
if ! command -v kubectl &> /dev/null; then
    echo "Error: kubectl is not installed or not in PATH"
    exit 1
fi

# Check if we can connect to the cluster
if ! kubectl cluster-info &> /dev/null; then
    echo "Error: Cannot connect to Kubernetes cluster"
    exit 1
fi

echo ""
echo "Connected to cluster:"
kubectl cluster-info | head -1

# Set dry run flag
DRY_RUN_FLAG=""
if [ "$DRY_RUN" = "true" ]; then
    DRY_RUN_FLAG="--dry-run=client"
    echo ""
    echo "*** DRY RUN MODE - No resources will be created ***"
fi

echo ""
echo "=== Deploying Bermuda DB Components ==="

# Create namespace
echo ""
echo "1. Creating namespace..."
kubectl apply $DRY_RUN_FLAG -f "$SCRIPT_DIR/namespace.yaml"

# Create RBAC
echo ""
echo "2. Creating RBAC resources..."
kubectl apply $DRY_RUN_FLAG -f "$SCRIPT_DIR/rbac.yaml"

# Create secrets (only if not dry run)
if [ "$DRY_RUN" != "true" ]; then
    echo ""
    echo "3. Creating secrets..."
    echo "WARNING: Using default secrets. Change these in production!"
    kubectl apply -f "$SCRIPT_DIR/secret.yaml"
else
    echo ""
    echo "3. Secrets (skipped in dry run)"
fi

# Create ConfigMap
echo ""
echo "4. Creating configuration..."
kubectl apply $DRY_RUN_FLAG -f "$SCRIPT_DIR/configmap.yaml"

# Create PVCs
echo ""
echo "5. Creating persistent volumes..."
kubectl apply $DRY_RUN_FLAG -f "$SCRIPT_DIR/pvc.yaml"

# Create Services
echo ""
echo "6. Creating services..."
kubectl apply $DRY_RUN_FLAG -f "$SCRIPT_DIR/service.yaml"

# Create Deployment
echo ""
echo "7. Creating deployment..."
kubectl apply $DRY_RUN_FLAG -f "$SCRIPT_DIR/deployment.yaml"

# Create Ingress (optional)
if [ -f "$SCRIPT_DIR/ingress.yaml" ]; then
    echo ""
    echo "8. Creating ingress..."
    echo "NOTE: Update hostnames in ingress.yaml for your domain"
    kubectl apply $DRY_RUN_FLAG -f "$SCRIPT_DIR/ingress.yaml"
fi

# Create Monitoring resources (optional)
if [ -f "$SCRIPT_DIR/monitoring.yaml" ]; then
    echo ""
    echo "9. Creating monitoring resources..."
    echo "NOTE: Requires Prometheus Operator"
    kubectl apply $DRY_RUN_FLAG -f "$SCRIPT_DIR/monitoring.yaml" || echo "Warning: Failed to create monitoring resources (Prometheus Operator may not be installed)"
fi

if [ "$DRY_RUN" != "true" ]; then
    echo ""
    echo "=== Waiting for deployment to be ready ==="
    
    echo "Waiting for pods to be ready..."
    kubectl wait --for=condition=ready pod -l app.kubernetes.io/name=bermuda-db -n $NAMESPACE --timeout=300s
    
    echo ""
    echo "=== Deployment Status ==="
    
    # Show deployment status
    echo "Deployment status:"
    kubectl get deployment bermuda-db -n $NAMESPACE
    
    echo ""
    echo "Pod status:"
    kubectl get pods -l app.kubernetes.io/name=bermuda-db -n $NAMESPACE
    
    echo ""
    echo "Service status:"
    kubectl get services -n $NAMESPACE
    
    echo ""
    echo "PVC status:"
    kubectl get pvc -n $NAMESPACE
    
    # Get external IP if LoadBalancer service exists
    EXTERNAL_IP=$(kubectl get service bermuda-db-external -n $NAMESPACE -o jsonpath='{.status.loadBalancer.ingress[0].ip}' 2>/dev/null || echo "")
    if [ -n "$EXTERNAL_IP" ]; then
        echo ""
        echo "External IP: $EXTERNAL_IP"
        echo "Database connection: $EXTERNAL_IP:27017"
        echo "Web interface: http://$EXTERNAL_IP:8080"
    fi
    
    # Get ingress info
    INGRESS_HOST=$(kubectl get ingress bermuda-db-ingress -n $NAMESPACE -o jsonpath='{.spec.rules[0].host}' 2>/dev/null || echo "")
    if [ -n "$INGRESS_HOST" ]; then
        echo ""
        echo "Ingress hostname: $INGRESS_HOST"
        echo "Web interface: https://$INGRESS_HOST"
    fi
    
    echo ""
    echo "=== Post-Deployment Instructions ==="
    echo ""
    echo "1. Check deployment status:"
    echo "   kubectl get all -n $NAMESPACE"
    echo ""
    echo "2. View logs:"
    echo "   kubectl logs -l app.kubernetes.io/name=bermuda-db -n $NAMESPACE"
    echo ""
    echo "3. Port forward for local access:"
    echo "   kubectl port-forward service/bermuda-db 27017:27017 8080:8080 -n $NAMESPACE"
    echo ""
    echo "4. Test connection:"
    echo "   curl http://localhost:8080/health"
    echo ""
    echo "5. Scale deployment:"
    echo "   kubectl scale deployment bermuda-db --replicas=5 -n $NAMESPACE"
    echo ""
    echo "6. Update configuration:"
    echo "   kubectl edit configmap bermuda-db-config -n $NAMESPACE"
    echo "   kubectl rollout restart deployment bermuda-db -n $NAMESPACE"
    echo ""
    echo "SECURITY REMINDER:"
    echo "- Change default JWT secret in production"
    echo "- Update TLS certificates"
    echo "- Review and customize RBAC permissions"
    echo "- Configure proper ingress hostnames"
    echo "- Set up monitoring and alerting"
    
else
    echo ""
    echo "=== Dry Run Complete ==="
    echo "No resources were created. Remove --dry-run to deploy."
fi

echo ""
echo "Bermuda DB deployment completed successfully!"