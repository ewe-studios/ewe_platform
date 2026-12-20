# Deploy and manage isolated sandbox workloads

Developers select a registered host and deploy a program by name.
The client and host keep each deployment's records and files separate.
Each Cloudflare control plane belongs to one account and one owner email.
The account, normalized owner email and control-plane name identify the plane.
Users can reopen their own workloads after a restart.

[Story 04](stories/04-deploy-to-a-named-host/STORY.md) describes the deployment outcome.
[Task 07](tasks/07-deployment-storage/task.md) defines the storage checks.
The [workbench](WORKBENCH.md) covers the other sandbox and agent service tasks.

[Task 08](tasks/08-operation-history/task.md) covers operation status and recovery. Both the client and control plane store task history.
