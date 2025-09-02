# DropIQ Terabox-like Secure Storage Application

A high-performance, secure cloud storage application built with Rust that combines enterprise-grade security with AI-powered file management capabilities. This application provides a Terabox-like experience with enhanced privacy, advanced search, and intelligent file organization.

## 🚀 Key Features

### Core Storage Capabilities
- **Multi-Provider Storage**: Pluggable storage layer supporting Terabox and local storage
- **File Management**: Upload, download, delete, and organize files with ease
- **Storage Quotas**: Per-user storage limits with tier-based subscriptions
- **Real-time Usage Tracking**: Live monitoring of storage consumption

### 🔐 Security Features
- **Military-Grade Encryption**: ChaCha20Poly1305 algorithm for lightweight, secure encryption
- **End-to-End Encryption**: Files encrypted before leaving the client device
- **Authentication**: Auth0 integration with secure JWT tokens
- **Rate Limiting**: Per-user rate limiting to prevent abuse
- **IP Tracking**: Comprehensive security logging and monitoring
- **Password Protection**: Optional password protection for shared files

### 🤖 AI-Powered Capabilities
- **Smart Categorization**: Automatic file categorization using machine learning
- **Visual Search**: Find images using natural language descriptions
- **Object Detection**: Identify objects, people, and scenes in images
- **Text Extraction**: OCR capabilities for extracting text from images and documents
- **Content Analysis**: Automatic tagging and metadata generation
- **Quality Assessment**: AI-based quality and aesthetic scoring for images
- **Smart Recommendations**: Personalized file suggestions based on usage patterns

### 🔗 Sharing & Collaboration
- **Flexible Sharing**: Share files via links, email, or social media
- **Access Controls**: Set permissions (view, download, edit) for shared content
- **Share Expiration**: Time-based or usage-based share expiration
- **Password Protection**: Optional passwords for shared links
- **Social Media Integration**: Direct sharing to WhatsApp, Facebook, Twitter, etc.
- **Activity Tracking**: Monitor who accessed your shared files and when

### 💰 Subscription & Payments
- **Tiered Subscriptions**: Free, Basic, Premium, and Enterprise plans
- **Indian Payment Gateway**: Razorpay integration for seamless payments
- **Usage-Based Billing**: Pay only for the storage you use
- **Automatic Upgrades/Downgrades**: Flexible plan management

## 🛠 Technology Stack

### Backend
- **Rust**: High-performance, memory-safe language
- **Actix-Web**: Blazing fast web framework
- **SQLx**: Async database access with compile-time checked queries
- **PostgreSQL**: Robust relational database

### Security
- **ChaCha20Poly1305**: Lightweight encryption algorithm
- **Bcrypt**: Secure password hashing
- **JWT**: Secure token-based authentication
- **Auth0**: Enterprise-grade authentication

### AI/ML Components
- **Tract-ONNX**: ONNX runtime for local ML inference
- **OpenAI API**: Advanced AI capabilities (optional)
- **Tantivy**: Full-text search engine
- **Image Processing**: Advanced image analysis and manipulation

### Infrastructure
- **Docker**: Containerization for easy deployment
- **Kubernetes**: Orchestration for scalable deployments
- **CI/CD**: Automated testing and deployment pipelines
- **Monitoring**: Comprehensive logging and performance tracking

## 📊 CI/CD Pipeline

Our continuous integration and deployment pipeline includes:

- **Automated Testing**: Unit tests, integration tests, and security scans
- **Docker Builds**: Automated container builds on each commit
- **Kubernetes Deployment**: Zero-downtime deployments to production
- **Performance Monitoring**: Real-time performance metrics and alerts
- **Security Scanning**: Continuous vulnerability assessment

## 🔌 API Documentation

### Authentication
All API endpoints require JWT authentication obtained through Auth0.
## 🎯 Roadmap & TODO

### Upcoming Features
- [ ] Mobile applications (iOS and Android)
- [ ] File versioning and history
- [ ] Advanced collaboration features
- [ ] Two-factor authentication
- [ ] Blockchain-based verification
- [ ] Advanced video processing capabilities
- [ ] Desktop sync client

### AI Enhancements
- [ ] Face recognition and grouping
- [ ] Advanced content moderation
- [ ] Smart album creation
- [ ] Predictive storage management
- [ ] Natural language processing for file search

### Infrastructure Improvements
- [ ] Multi-region deployment
- [ ] Advanced caching layer
- [ ] Cold storage integration
- [ ] Backup and disaster recovery

## 📸 Screenshots

*Screenshots will be added soon showcasing:*
- File management interface
- AI-powered search results
- Sharing dialog with options
- Storage usage dashboard
- Subscription management page

**Note**: This application is currently in development. Some features may not be fully implemented yet. Refer to the roadmap section for planned features and timeline.