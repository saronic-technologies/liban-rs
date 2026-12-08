#[cfg(test)]
mod tests {
    use crate::packet::state::{
        SystemState, UnixTime, Status, PositionStdDev, VelocityStdDev,
        EulerOrientationStdDev, RawSensors, SensorTemperature,
        GnssPositionVelocityTime, GnssOrientation, FormattedTime,
        SystemStatus, FilterStatus, GnssFixType, GnssPvtStatus, GnssOrientationStatus,
        ExternalMagnetometers, ExternalMagnetometersFlags,
        AutomaticMagneticCalibrationStatus, MagneticCalibrationFlags, MagneticCalibrationMethod,
        ExternalSvs,
        AidingSourceOrigin, AidingSourceStatus, AidingSourceStatusField,
    };
    use binrw::{BinRead, BinWrite};
    use std::{f32::consts::{FRAC_PI_2, PI}, f64::consts::{FRAC_PI_4, FRAC_PI_6}};

    #[test]
    fn test_system_state_packet_length() {
        let packet = SystemState {
            system_status: SystemStatus::default(),
            filter_status: FilterStatus::ORIENTATION_FILTER_INITIALISED,
            unix_time_seconds: 1640995200,
            microseconds: 123456,
            latitude: FRAC_PI_4,
            longitude: FRAC_PI_6,
            height: 100.5,
            velocity_north: 1.5,
            velocity_east: 2.5,
            velocity_down: -0.1,
            body_acceleration_x: 0.02,
            body_acceleration_y: -0.01,
            body_acceleration_z: 9.81,
            g_force: 1.0,
            roll: 15.0_f32.to_radians(),
            pitch: 0.17453293,
            heading: FRAC_PI_2,
            angular_velocity_x: 0.001,
            angular_velocity_y: 0.002,
            angular_velocity_z: 0.003,
            latitude_std_dev: 0.5,
            longitude_std_dev: 0.6,
            height_std_dev: 1.0,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 100, "SystemState should be 100 bytes");
    }

    #[test]
    fn test_unix_time_packet_length() {
        let packet = UnixTime {
            unix_time_seconds: 1640995200,
            microseconds: 123456,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 8, "UnixTime should be 8 bytes");
    }

    #[test]
    fn test_status_packet_length() {
        let packet = Status {
            system_status: SystemStatus::GNSS_FAILURE | SystemStatus::INTERNAL_DATA_LOGGING_ERROR,
            filter_status: FilterStatus::ORIENTATION_FILTER_INITIALISED
                | FilterStatus::HEADING_INITIALISED,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 4, "Status should be 4 bytes");
    }

    #[test]
    fn test_position_std_dev_packet_length() {
        let packet = PositionStdDev {
            latitude_std_dev: 0.5,
            longitude_std_dev: 0.6,
            height_std_dev: 1.0,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 12, "PositionStdDev should be 12 bytes");
    }

    #[test]
    fn test_velocity_std_dev_packet_length() {
        let packet = VelocityStdDev {
            velocity_north_std_dev: 0.1,
            velocity_east_std_dev: 0.2,
            velocity_down_std_dev: 0.3,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 12, "VelocityStdDev should be 12 bytes");
    }

    #[test]
    fn test_euler_orientation_std_dev_packet_length() {
        let packet = EulerOrientationStdDev {
            roll_std_dev: 0.01,
            pitch_std_dev: 0.015,
            heading_std_dev: 0.02,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 12, "EulerOrientationStdDev should be 12 bytes");
    }

    #[test]
    fn test_raw_sensors_packet_length() {
        let packet = RawSensors {
            accelerometer_x: 0.02,
            accelerometer_y: -0.01,
            accelerometer_z: 9.81,
            gyroscope_x: 0.001,
            gyroscope_y: 0.002,
            gyroscope_z: 0.003,
            imu_temperature: 25.0,
            pressure: 101325.0,
            pressure_temperature: 24.5,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 48, "RawSensors should be 48 bytes");
    }

    #[test]
    fn test_sensor_temperature_packet_length() {
        let packet = SensorTemperature {
            accelerometer_temp_0: 25.0,
            accelerometer_temp_1: 25.1,
            accelerometer_temp_2: 25.2,
            gyroscope_temp_0: 26.0,
            gyroscope_temp_1: 26.1,
            gyroscope_temp_2: 26.2,
            pressure_sensor_temp: 24.5,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 32, "SensorTemperature should be 32 bytes");
    }

    #[test]
    fn test_gnss_position_velocity_time_packet_length() {
        let packet = GnssPositionVelocityTime {
            gnss_id: 0,
            status: GnssPvtStatus::from_gnss_fix(GnssFixType::Fix3D)
                | GnssPvtStatus::VELOCITY_VALID
                | GnssPvtStatus::TIME_VALID,
            posix_time_seconds: 1700000000,
            posix_time_microseconds: 500000,
            latitude: FRAC_PI_4,
            longitude: FRAC_PI_6,
            altitude: 100.5,
            position_std_dev_north: 0.5,
            position_std_dev_east: 0.6,
            position_std_dev_down: 1.0,
            velocity_north: 1.5,
            velocity_east: 2.5,
            velocity_down: -0.1,
            velocity_std_dev_north: 0.01,
            velocity_std_dev_east: 0.02,
            velocity_std_dev_down: 0.03,
            latency: 1000,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 76, "GnssPositionVelocityTime should be 76 bytes");
    }

    #[test]
    fn test_gnss_orientation_packet_length() {
        let packet = GnssOrientation {
            gnss_id: 0,
            status: GnssOrientationStatus::from_bits_retain(0x0007u16), // RtkFixed
            posix_time_seconds: 1700000000,
            posix_time_microseconds: 500000,
            azimuth: FRAC_PI_2,
            azimuth_std_dev: 0.01,
            tilt: 0.0,
            tilt_std_dev: 0.02,
            baseline_length: 1.0,
            latency: 500,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 36, "GnssOrientation should be 36 bytes");
    }

    #[test]
    fn test_system_state_round_trip() {
        let original = SystemState {
            system_status: SystemStatus::SYSTEM_FAILURE | SystemStatus::GNSS_ANTENNA_DISCONNECTED,
            filter_status: FilterStatus::NAVIGATION_FILTER_INITIALISED
                | FilterStatus::UTC_TIME_INITIALISED,
            unix_time_seconds: 1700000000,
            microseconds: 999999,
            latitude: -0.34906585,
            longitude: 2.6179939,
            height: -50.25,
            velocity_north: -5.0,
            velocity_east: 10.2,
            velocity_down: 0.5,
            body_acceleration_x: -0.1,
            body_acceleration_y: 0.05,
            body_acceleration_z: 9.75,
            g_force: 0.98,
            roll: -0.17453293,
            pitch: 0.08726646,
            heading: PI,
            angular_velocity_x: -0.01,
            angular_velocity_y: 0.005,
            angular_velocity_z: -0.002,
            latitude_std_dev: 1.2,
            longitude_std_dev: 1.5,
            height_std_dev: 2.0,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        original.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 100);

        let mut cursor = std::io::Cursor::new(&bytes);
        let deserialized = SystemState::read_le(&mut cursor).expect("Failed to deserialize");
        assert_eq!(deserialized, original);
    }

    #[test]
    fn test_gnss_pvt_round_trip() {
        let original = GnssPositionVelocityTime {
            gnss_id: 1,
            status: GnssPvtStatus::from_gnss_fix(GnssFixType::RtkFixed)
                | GnssPvtStatus::VELOCITY_VALID
                | GnssPvtStatus::TIME_VALID,
            posix_time_seconds: 1700000000,
            posix_time_microseconds: 123456,
            latitude: 0.6,
            longitude: -1.2,
            altitude: 50.0,
            position_std_dev_north: 0.01,
            position_std_dev_east: 0.02,
            position_std_dev_down: 0.03,
            velocity_north: 1.0,
            velocity_east: 2.0,
            velocity_down: -0.5,
            velocity_std_dev_north: 0.001,
            velocity_std_dev_east: 0.002,
            velocity_std_dev_down: 0.003,
            latency: 5000,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        original.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 76);

        let mut cursor = std::io::Cursor::new(&bytes);
        let deserialized = GnssPositionVelocityTime::read_le(&mut cursor).expect("Failed to deserialize");
        assert_eq!(deserialized, original);
    }

    #[test]
    fn test_gnss_orientation_round_trip() {
        let original = GnssOrientation {
            gnss_id: 0,
            status: GnssOrientationStatus::from_bits_retain(0x0006u16), // RtkFloat
            posix_time_seconds: 1700000000,
            posix_time_microseconds: 654321,
            azimuth: 1.5,
            azimuth_std_dev: 0.01,
            tilt: 0.05,
            tilt_std_dev: 0.02,
            baseline_length: 1.2,
            latency: 3000,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        original.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 36);

        let mut cursor = std::io::Cursor::new(&bytes);
        let deserialized = GnssOrientation::read_le(&mut cursor).expect("Failed to deserialize");
        assert_eq!(deserialized, original);
    }

    #[test]
    fn test_position_std_dev_round_trip() {
        let original = PositionStdDev {
            latitude_std_dev: 0.5,
            longitude_std_dev: 0.6,
            height_std_dev: 1.0,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        original.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();

        let mut cursor = std::io::Cursor::new(&bytes);
        let deserialized = PositionStdDev::read_le(&mut cursor).expect("Failed to deserialize");
        assert_eq!(deserialized, original);
    }

    #[test]
    fn test_velocity_std_dev_round_trip() {
        let original = VelocityStdDev {
            velocity_north_std_dev: 0.1,
            velocity_east_std_dev: 0.2,
            velocity_down_std_dev: 0.3,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        original.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();

        let mut cursor = std::io::Cursor::new(&bytes);
        let deserialized = VelocityStdDev::read_le(&mut cursor).expect("Failed to deserialize");
        assert_eq!(deserialized, original);
    }

    #[test]
    fn test_formatted_time() {
        let cases = [
            // (year, month, day, hour, minute, second), (doy, dow), expected)
            // values generated from python reference script
            ((1900, 1, 1, 0, 0, 0), (0, 1), -2208988800),
            ((1969, 12, 31, 23, 59, 59), (364, 3), -1),
            ((1970, 1, 1, 0, 0, 0), (0, 4), 0),
            ((1970, 1, 1, 0, 0, 1), (0, 4), 1),
            ((1970, 1, 1, 1, 0, 0), (0, 4), 3600),
            ((1970, 1, 2, 0, 0, 0), (1, 5), 86400),
            ((2000, 1, 1, 0, 0, 0), (0, 6), 946684800),
            ((2000, 2, 29, 0, 0, 0), (59, 2), 951782400),
            ((2001, 9, 9, 1, 46, 40), (251, 0), 1000000000),
            ((2009, 2, 13, 23, 31, 30), (43, 5), 1234567890),
            ((2012, 2, 29, 12, 0, 0), (59, 3), 1330516800),
            ((2021, 1, 1, 0, 0, 0), (0, 5), 1609459200),
            ((2038, 1, 19, 3, 14, 7), (18, 2), 2147483647),
            ((2038, 1, 19, 3, 14, 8), (18, 2), 2147483648),
            ((2100, 2, 28, 0, 0, 0), (58, 0), 4107456000),
            ((2100, 3, 1, 0, 0, 0), (59, 1), 4107542400),
        ];
        for ((year, month, month_day, hour, minute, second), (year_day, week_day), expected_ts) in cases {
            let packet = FormattedTime {
                microseconds: 0,
                year,
                year_day,
                month: month - 1,
                month_day,
                week_day,
                hour,
                minute,
                second,
            };
            assert_eq!(packet.unix_time_seconds(), Some(expected_ts));
        }
    }

    #[test]
    fn test_formatted_time_mismatch() {
        let cases = [
            // (year, month, day, hour, minute, second), (doy, dow))
            // examples taken from other test, adjusted to be wrong
            ((1970, 1, 1, 0, 0, 0), (0, 5)), // bad dow
            ((1970, 1, 1, 0, 0, 1), (1, 4)), // bad doy
        ];
        for ((year, month, month_day, hour, minute, second), (year_day, week_day)) in cases {
            let packet = FormattedTime {
                microseconds: 0,
                year,
                year_day,
                month: month - 1,
                month_day,
                week_day,
                hour,
                minute,
                second,
            };
            assert!(packet.unix_time_seconds().is_none());
        }
    }

    #[test]
    fn test_external_magnetometers_packet_length() {
        let packet = ExternalMagnetometers {
            delay: 0.01,
            magnetometer_x: 220.0,
            magnetometer_y: -35.5,
            magnetometer_z: 410.0,
            flags: ExternalMagnetometersFlags::OVER_RANGE,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 17, "ExternalMagnetometers should be 17 bytes");

        let mut cursor = std::io::Cursor::new(&bytes);
        let deserialized = ExternalMagnetometers::read_le(&mut cursor).expect("Failed to deserialize");
        assert_eq!(deserialized, packet);
    }

    #[test]
    fn test_automatic_magnetic_calibration_status_packet_length() {
        let packet = AutomaticMagneticCalibrationStatus {
            method: MagneticCalibrationMethod::Online,
            flags: MagneticCalibrationFlags::READY | MagneticCalibrationFlags::COARSE_COMPLETE,
            convergence: 0.85,
            scale_factor_x: 1.01,
            scale_factor_y: 0.99,
            scale_factor_z: 1.0,
            soft_iron_x: 0.02,
            soft_iron_y: -0.01,
            soft_iron_z: 0.03,
            hard_iron_x: 12.5,
            hard_iron_y: -8.25,
            hard_iron_z: 3.75,
            scale_factor_std_dev_x: 0.001,
            scale_factor_std_dev_y: 0.002,
            scale_factor_std_dev_z: 0.003,
            soft_iron_std_dev_x: 0.0001,
            soft_iron_std_dev_y: 0.0002,
            soft_iron_std_dev_z: 0.0003,
            hard_iron_std_dev_x: 0.5,
            hard_iron_std_dev_y: 0.6,
            hard_iron_std_dev_z: 0.7,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 78, "AutomaticMagneticCalibrationStatus should be 78 bytes");

        let mut cursor = std::io::Cursor::new(&bytes);
        let deserialized = AutomaticMagneticCalibrationStatus::read_le(&mut cursor).expect("Failed to deserialize");
        assert_eq!(deserialized, packet);
    }

    #[test]
    fn test_external_svs_packet_length() {
        let packet = ExternalSvs {
            pressure: 10.5,
            temperature: 14.0,
            sound_velocity: 1500.0,
            salinity: 35.0,
            density: 1025.0,
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 28, "ExternalSvs should be 28 bytes");

        let mut cursor = std::io::Cursor::new(&bytes);
        let deserialized = ExternalSvs::read_le(&mut cursor).expect("Failed to deserialize");
        assert_eq!(deserialized, packet);
    }

    #[test]
    fn test_aiding_source_status_packet_length() {
        let packet = AidingSourceStatus {
            internal_gnss_pvt: AidingSourceStatusField(0b011),
            internal_gnss_orientation: AidingSourceStatusField(0b011),
            internal_magnetometers: AidingSourceStatusField(0),
            internal_pressure: AidingSourceStatusField(0b111),
            external_gnss_pvt: AidingSourceStatusField((1 << 10) | 0b011),
            external_gnss_orientation: AidingSourceStatusField(0),
            external_position: AidingSourceStatusField(0),
            external_odometer: AidingSourceStatusField((3 << 10) | 0b001),
            external_heading: AidingSourceStatusField(0),
            external_pressure: AidingSourceStatusField(0),
            external_velocity: AidingSourceStatusField(0),
            external_position_velocity: AidingSourceStatusField(0),
            external_body_velocity: AidingSourceStatusField(0),
            external_air_data: AidingSourceStatusField(0),
            external_magnetometers: AidingSourceStatusField(0),
            external_lvs: AidingSourceStatusField(0),
            internal_depth_sensor: AidingSourceStatusField(0),
            external_subsonus: AidingSourceStatusField(0),
            external_dvl_data: AidingSourceStatusField(0),
            external_depth: AidingSourceStatusField(0),
            external_usbl: AidingSourceStatusField(0),
        };

        let mut cursor = std::io::Cursor::new(Vec::new());
        packet.write_le(&mut cursor).expect("Failed to serialize");
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 64, "AidingSourceStatus should be 64 bytes");

        let mut cursor = std::io::Cursor::new(&bytes);
        let deserialized = AidingSourceStatus::read_le(&mut cursor).expect("Failed to deserialize");
        assert_eq!(deserialized, packet);
    }

    #[test]
    fn test_aiding_source_status_field_accessors() {
        let field = AidingSourceStatusField((2 << 10) | 0b011);
        assert!(field.online());
        assert!(field.valid());
        assert!(!field.fault());
        assert!(matches!(field.origin(), AidingSourceOrigin::AuxPort));

        let field = AidingSourceStatusField((7 << 10) | 0b100);
        assert!(!field.online());
        assert!(!field.valid());
        assert!(field.fault());
        assert!(matches!(field.origin(), AidingSourceOrigin::DataStream4));

        let field = AidingSourceStatusField(9 << 10);
        assert!(matches!(field.origin(), AidingSourceOrigin::Unknown));
    }
}
