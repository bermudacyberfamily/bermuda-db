class BermudaDb < Formula
  desc "High-performance document database with BQL query language"
  homepage "https://github.com/bermuda-family/bermuda-db"
  url "https://github.com/bermuda-family/bermuda-db/archive/v1.0.0.tar.gz"
  sha256 "placeholder_sha256_hash_will_be_calculated_during_release"
  license "Apache-2.0"
  head "https://github.com/bermuda-family/bermuda-db.git", branch: "main"

  depends_on "rust" => :build

  def install
    # Build the project
    system "cargo", "build", "--release", "--locked"
    
    # Install binary
    bin.install "target/release/bermuda-db"
    
    # Create CLI tool symlinks
    bin.install_symlink "bermuda-db" => "bermuda-cli"
    bin.install_symlink "bermuda-db" => "bermuda-admin"
    
    # Install configuration files
    etc.install "config/default.toml" => "bermuda-db/bermuda-db.toml"
    
    # Create data and log directories
    (var/"bermuda-db/data").mkpath
    (var/"log/bermuda-db").mkpath
    
    # Install man page
    man1.install "docs/bermuda-db.1"
    
    # Install documentation
    doc.install "README.md"
    doc.install "docs/" if Dir.exist?("docs/")
    
    # Install logo and assets
    share.install "assets/" if Dir.exist?("assets/")
  end

  def post_install
    # Create default configuration if it doesn't exist
    config_file = etc/"bermuda-db/bermuda-db.toml"
    
    unless config_file.exist?
      config_file.write <<~EOS
        [server]
        host = "0.0.0.0"
        port = 27017
        data_dir = "#{var}/bermuda-db/data"
        log_dir = "#{var}/log/bermuda-db"

        [performance]
        memory_limit = "2GB"
        thread_pool_size = 8
        compression = "lz4"
        cache_size = "512MB"

        [security]
        enable_auth = false
        jwt_secret = "change-this-in-production"

        [network]
        enable_websocket = true
        cors_origins = ["http://localhost:8080"]
        max_connections = 1000

        [logging]
        level = "info"
        file_rotation = true
        max_size = "100MB"
      EOS
    end

    ohai "Bermuda DB installed successfully!"
    ohai "Configuration file: #{config_file}"
    ohai "Data directory: #{var}/bermuda-db/data"
    ohai "Log directory: #{var}/log/bermuda-db"
    ohai ""
    ohai "To start Bermuda DB:"
    ohai "  brew services start bermuda-db"
    ohai ""
    ohai "To connect with CLI:"
    ohai "  bermuda-cli --host localhost --port 27017"
    ohai ""
    ohai "Web interface will be available at http://localhost:8080"
  end

  service do
    run [opt_bin/"bermuda-db", "--config", etc/"bermuda-db/bermuda-db.toml"]
    keep_alive true
    run_type :immediate
    working_dir var/"bermuda-db"
    log_path var/"log/bermuda-db/stdout.log"
    error_log_path var/"log/bermuda-db/stderr.log"
    environment_variables BERMUDA_DB_HOME: opt_prefix,
                          BERMUDA_DB_DATA: var/"bermuda-db/data"
  end

  test do
    # Test that the binary runs and shows version
    output = shell_output("#{bin}/bermuda-db --version 2>&1")
    assert_match "bermuda-db", output.downcase
    
    # Test CLI tool symlink
    assert_predicate bin/"bermuda-cli", :exist?
    assert_predicate bin/"bermuda-admin", :exist?
    
    # Test configuration file
    assert_predicate etc/"bermuda-db/bermuda-db.toml", :exist?
    
    # Test basic functionality (start server in background)
    port = free_port
    config = testpath/"test-config.toml"
    config.write <<~EOS
      [server]
      host = "127.0.0.1"
      port = #{port}
      data_dir = "#{testpath}/data"
      log_dir = "#{testpath}/logs"
      
      [performance]
      memory_limit = "128MB"
      thread_pool_size = 2
      compression = "none"
      
      [security]
      enable_auth = false
    EOS
    
    # Start server in background
    pid = fork do
      exec bin/"bermuda-db", "--config", config.to_s
    end
    
    sleep 5  # Give it time to start
    
    begin
      # Test if server is responding
      system "curl", "-f", "http://127.0.0.1:#{port}/health"
      assert $?.success?, "Server health check failed"
    ensure
      Process.kill("TERM", pid) rescue nil
      Process.wait(pid) rescue nil
    end
  end
end