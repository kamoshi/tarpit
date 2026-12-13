{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.archive-tarpit;
in
with lib;
{
  options.services.archive-tarpit = {
    enable = mkEnableOption "the synthetic archive tarpit";
    package = mkOption {
      type = types.package;
      default = pkgs.archive-tarpit;
    };
    host = mkOption {
      type = types.str;
      default = "127.0.0.1";
    };
    port = mkOption {
      type = types.port;
      default = 8080;
    };
    maxConnections = mkOption {
      type = types.ints.positive;
      default = 32;
    };
    maxConnectionsPerIp = mkOption {
      type = types.ints.positive;
      default = 4;
    };
    maxStreamDurationSecs = mkOption {
      type = types.ints.positive;
      default = 120;
    };
    maxWordsPerStream = mkOption {
      type = types.ints.positive;
      default = 500;
    };
    wordDelayMs = mkOption {
      type = types.ints.positive;
      default = 25;
    };
    memoryMax = mkOption {
      type = types.str;
      default = "256M";
    };
    cpuQuota = mkOption {
      type = types.str;
      default = "50%";
    };
  };
  config = mkIf cfg.enable {
    users.users.archive-tarpit = {
      isSystemUser = true;
      group = "archive-tarpit";
    };
    users.groups.archive-tarpit = { };
    systemd.services.archive-tarpit = {
      description = "Synthetic archive tarpit";
      wantedBy = [ "multi-user.target" ];
      after = [ "network.target" ];
      serviceConfig = {
        User = "archive-tarpit";
        Group = "archive-tarpit";
        ExecStart = "${cfg.package}/bin/archive-tarpit";
        WorkingDirectory = cfg.package;
        Restart = "on-failure";
        NoNewPrivileges = true;
        PrivateTmp = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectControlGroups = true;
        RestrictSUIDSGID = true;
        LockPersonality = true;
        MemoryMax = cfg.memoryMax;
        CPUQuota = cfg.cpuQuota;
      };
      environment = {
        BIND_ADDRESS = "${cfg.host}:${toString cfg.port}";
        MAX_CONNECTIONS = toString cfg.maxConnections;
        MAX_CONNECTIONS_PER_IP = toString cfg.maxConnectionsPerIp;
        MAX_STREAM_DURATION_SECS = toString cfg.maxStreamDurationSecs;
        MAX_WORDS_PER_STREAM = toString cfg.maxWordsPerStream;
        WORD_DELAY_MS = toString cfg.wordDelayMs;
      };
    };
  };
}
